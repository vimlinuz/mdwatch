use actix_web::{HttpRequest, Responder, web};
use actix_ws::Message;
use colored::Colorize;
use notify::RecursiveMode;
use notify::event::ModifyKind;
use notify_debouncer_full::{DebounceEventResult, new_debouncer, notify::*};
use std::path::Path;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

use super::FileInfo;
use super::get_markdown;

fn matches_file(event: &Event, file: &Path) -> bool {
    // Rename events can include both the source and destination.
    event.paths.iter().any(|path| path == file)
}

pub async fn ws_handler(
    req: HttpRequest,
    body: web::Payload,
    file_info: web::Data<FileInfo>,
) -> actix_web::Result<impl Responder> {
    let (response, mut session, mut messages) = actix_ws::handle(&req, body)?;
    // Resolve the directory only: the file may be replaced or removed by an editor.
    let base_dir = tokio::fs::canonicalize(&file_info.base_dir)
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?;
    let file_name = file_info
        .file
        .file_name()
        .ok_or_else(|| actix_web::error::ErrorInternalServerError("Failed to get file name"))?;
    let file = base_dir.join(file_name);
    // One pending refresh covers any number of saves. Register the watcher before
    // reading the initial snapshot so changes during a reconnect aren't lost.
    let (watch_tx, mut notify_rx) = mpsc::channel::<()>(1);
    let watched_file = file.clone();

    let mut debouncer = new_debouncer(
        Duration::from_millis(200),
        None,
        move |result: DebounceEventResult| match result {
            Ok(events) => {
                if events.iter().any(|event| {
                    matches_file(event, &watched_file)
                        && matches!(
                            event.kind,
                            EventKind::Create(_)
                                | EventKind::Remove(_)
                                | EventKind::Modify(ModifyKind::Name(_) | ModifyKind::Data(_))
                        )
                }) {
                    let _ = watch_tx.try_send(());
                }
            }
            Err(errors) => errors
                .iter()
                .for_each(|error| eprintln!("{} Watch error: {error:?}", "Error:".red().bold())),
        },
    )
    .map_err(actix_web::error::ErrorInternalServerError)?;

    debouncer
        .watch(&base_dir, RecursiveMode::NonRecursive)
        .map_err(actix_web::error::ErrorInternalServerError)?;

    actix_web::rt::spawn(async move {
        let mut heartbeat = tokio::time::interval(Duration::from_secs(20));
        heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        heartbeat.tick().await;
        let mut last_pong = Instant::now();
        let mut refresh = true;

        loop {
            if refresh {
                match get_markdown(&file).await {
                    Ok(html) => {
                        if session.text(html).await.is_err() {
                            break;
                        }
                    }
                    Err(error) => {
                        eprintln!("{} Error reading markdown: {error}", "Error:".red().bold());
                        break;
                    }
                }
                refresh = false;
            }

            tokio::select! {
                message = messages.recv() => match message {
                    Some(Ok(Message::Ping(bytes))) => {
                        if session.pong(&bytes).await.is_err() { break; }
                    }
                    Some(Ok(Message::Pong(_))) => last_pong = Instant::now(),
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    _ => {}
                },
                _ = heartbeat.tick() => {
                    if last_pong.elapsed() >= Duration::from_secs(60)
                        || session.ping(b"").await.is_err() {
                        break;
                    }
                    // Browsers handle protocol pings internally. A binary frame
                    // lets the preview detect a silent connection loss too.
                    if session.binary(web::Bytes::new()).await.is_err() { break; }
                }
                event = notify_rx.recv() => {
                    if event.is_none() { break; }
                    refresh = true;
                }
            }
        }

        drop(debouncer);
        let _ = session.close(None).await;
    });

    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::RemoveKind;

    #[test]
    fn ignores_same_filename_in_subdirectories() {
        let file = Path::new("project/README.md");
        let event = Event::new(EventKind::Remove(RemoveKind::File))
            .add_path("project/docs/README.md".into());
        assert!(!matches_file(&event, file));
    }

    #[test]
    fn matches_rename_destination() {
        let file = Path::new("project/README.md");
        let event = Event::new(EventKind::Modify(ModifyKind::Name(
            notify::event::RenameMode::Both,
        )))
        .add_path("project/temp".into())
        .add_path(file.to_owned());
        assert!(matches_file(&event, file));
    }
}
