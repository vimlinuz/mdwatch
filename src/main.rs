mod args;
mod test;
pub mod utils;
mod ws_handler;

use actix_files::NamedFile;
use actix_web::App;
use actix_web::HttpResponse;
use actix_web::HttpServer;
use actix_web::get;
use actix_web::web;
use args::MdwatchArgs;
use askama::Template;
use clap::Parser;
use colored::Colorize;
use local_ip_address::local_ip;

use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;

use utils::{get_embedded_file, get_markdown, get_random_port};
use ws_handler::ws_handler;

#[derive(Template)]
#[template(path = "main.html")]
struct Mdwatch {
    content: String,
    title: String,
}

#[get("/")]
async fn home(file_info: web::Data<FileInfo>) -> actix_web::Result<HttpResponse> {
    let file = &file_info.file;
    let file_name = match file.file_name() {
        Some(name) => name,
        None => {
            return Err(actix_web::error::ErrorInternalServerError(
                "Failed to get file name",
            ));
        }
    };

    if let Some(extension) = file.extension()
        && extension != "md"
    {
        eprintln!(
            "{} Unsupported file type: .{}",
            "Warning:".yellow().bold(),
            extension.to_string_lossy()
        );
        return Err(actix_web::error::ErrorInternalServerError(
            "Unsupported file type. Please provide a markdown (.md) file.",
        ));
    };

    let html_output = match get_markdown(&file.to_path_buf()).await {
        Ok(html) => html,
        Err(e) => {
            eprintln!(
                "{} Error processing markdown file: {e}",
                "Error:".red().bold()
            );
            return Err(actix_web::error::ErrorInternalServerError(
                "Failed to process markdown file",
            ));
        }
    };

    let template = Mdwatch {
        content: html_output,
        title: file_name.to_string_lossy().to_string(),
    };

    match template.render() {
        Ok(rendered) => Ok(HttpResponse::Ok().content_type("text/html").body(rendered)),
        Err(e) => {
            eprintln!("{} Template rendering error: {e}", "Error:".red().bold());

            Ok(HttpResponse::InternalServerError()
                .content_type("text/plain")
                .body("Failed to render template"))
        }
    }
}

/// Serve local image files referenced in the markdown.
/// Resolves the requested path relative to the markdown file's parent directory.
#[get("/_local_image/{path:.*}")]
async fn serve_local_image(
    path: web::Path<PathBuf>,
    file_info: web::Data<FileInfo>,
) -> actix_web::Result<NamedFile> {
    let requested = path.into_inner();
    let base_dir = &file_info.base_dir;
    let resolved = base_dir.join(&requested);

    // Canonicalize to prevent directory traversal attacks (e.g. ../../etc/passwd)
    let canonical = resolved
        .canonicalize()
        .map_err(|_| actix_web::error::ErrorNotFound("Image not found"))?;

    let base_canonical = base_dir
        .canonicalize()
        .map_err(|_| actix_web::error::ErrorInternalServerError("Invalid base directory"))?;

    if !canonical.starts_with(&base_canonical) {
        return Err(actix_web::error::ErrorForbidden(
            "Access denied: path outside base directory",
        ));
    }

    Ok(NamedFile::open(canonical)?)
}

#[get("/libs/fonts/{name}.woff2")]
async fn serve_font(name: web::Path<String>) -> actix_web::Result<HttpResponse> {
    let font = utils::Static::get(&format!("static/lib/fonts/{name}.woff2"))
        .ok_or_else(|| actix_web::error::ErrorNotFound("Font not found"))?;
    Ok(HttpResponse::Ok()
        .content_type("font/woff2")
        .body(font.data.into_owned()))
}

#[get("/libs/{lib}")]
async fn serve_libs(lib: web::Path<String>) -> actix_web::Result<HttpResponse> {
    let (content, content_type) = match lib.as_str() {
        "hljs-theme-dark" => (
            get_embedded_file("static/lib/github-dark.min.css"),
            "text/css",
        ),
        "hljs-theme-light" => (
            get_embedded_file("static/lib/github-light.min.css"),
            "text/css",
        ),
        "katex-style" => (get_embedded_file("static/lib/katex.min.css"), "text/css"),
        "style" => (get_embedded_file("static/global.css"), "text/css"),
        "mermaid-script" => (
            get_embedded_file("static/lib/mermaid.min.js"),
            "application/javascript",
        ),
        "hljs-script" => (
            get_embedded_file("static/lib/highlight.min.js"),
            "application/javascript",
        ),
        "katex-script" => (
            get_embedded_file("static/lib/katex.min.js"),
            "application/javascript",
        ),
        "client" => (
            get_embedded_file("static/client.js"),
            "application/javascript",
        ),
        _ => {
            return Err(actix_web::error::ErrorNotFound("lib not found"));
        }
    };
    Ok(HttpResponse::Ok().content_type(content_type).body(content))
}

#[derive(Clone)]
pub struct FileInfo {
    file: PathBuf,
    base_dir: PathBuf,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let args = MdwatchArgs::parse();

    let file = args.file;
    let ip = if args.public {
        String::from("0.0.0.0")
    } else {
        args.ip
    };

    let port = args.port.unwrap_or_else(get_random_port);

    // Resolve the parent directory of the markdown file for serving local images
    let base_dir: PathBuf = file
        .parent()
        .map(|p| {
            if p.as_os_str().is_empty() {
                PathBuf::from(".")
            } else {
                p.to_path_buf()
            }
        })
        .unwrap_or_else(|| PathBuf::from("."));

    let file_info = FileInfo { file, base_dir };

    if ip == "0.0.0.0" {
        eprintln!(
            "{} Binding to 0.0.0.0 exposes your server to the entire network!",
            "Warning:".yellow().bold()
        );
        eprintln!(
            "{} Make sure you trust your network or firewall settings.",
            "Note:".yellow()
        );
    }

    match HttpServer::new(move || {
        App::new()
            .route("/ws", web::get().to(ws_handler))
            .service(home)
            .service(serve_local_image)
            .service(serve_font)
            .service(serve_libs)
            .app_data(web::Data::new(file_info.clone()))
    })
    .bind(format!("{}:{}", ip, port))
    {
        Ok(server) => {
            let port = server.addrs()[0].port();
            let host = if ip == "0.0.0.0" {
                local_ip()
                    .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
                    .to_string()
            } else {
                ip.clone()
            };
            println!("{}", "Server running at:".green().bold());
            println!(" - {}", format!("http://{host}:{port}/").cyan());
            if let Err(e) = webbrowser::open(&format!("http://{}:{}/", ip, port)) {
                eprintln!("{} Failed to open browser: {e}", "Error:".red().bold());
            }
            server.run().await
        }
        Err(e) => {
            eprintln!("{} Failed to start server: {e}", "Error:".red().bold());
            std::process::exit(1);
        }
    }
}
