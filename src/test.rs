#[cfg(test)]
mod tests {
    use crate::utils::{rewrite_image_paths, sanitize_html};

    struct TestCase {
        input: &'static str,
        expected: &'static str,
    }

    #[test]
    fn test_rewrite_image_paths() {
        let test_cases = [
            TestCase {
                input: r#"<img src="image.png" alt="Image">"#,
                expected: r#"<img src="/_local_image/image.png" alt="Image">"#,
            },
            TestCase {
                input: r#"<img src="http://example.com/image.png" alt="Remote Image">"#,
                expected: r#"<img src="http://example.com/image.png" alt="Remote Image">"#,
            },
            TestCase {
                input: r#"<img src="data:image/png;base64,..." alt="Data URI">"#,
                expected: r#"<img src="data:image/png;base64,..." alt="Data URI">"#,
            },
            TestCase {
                input: r#"<img src="//example.com/image.png" alt="Protocol-relative URL">"#,
                expected: r#"<img src="//example.com/image.png" alt="Protocol-relative URL">"#,
            },
        ];

        for case in test_cases {
            let result = rewrite_image_paths(case.input);
            assert_eq!(
                result, case.expected,
                "Failed to rewrite image paths for input: {}",
                case.input
            );
        }
    }

    #[test]
    fn test_sanitize_preserves_math_and_code_classes() {
        let input = r#"<p><span class="math math-inline">E = mc^2</span></p>
<pre><code class="language-rust">fn main() {}</code></pre>
<pre class="mermaid">graph TD; A;</pre>"#;
        let result = sanitize_html(input);
        assert!(
            result.contains(r#"class="math math-inline""#),
            "math class stripped: {result}"
        );
        assert!(
            result.contains(r#"class="language-rust""#),
            "code language class stripped: {result}"
        );
        assert!(
            result.contains(r#"class="mermaid""#),
            "mermaid class stripped: {result}"
        );
    }
}

#[test]
fn markdown_tasks_are_read_only() {
    let html = crate::utils::render_markdown("- [x] Done\n- [ ] Next");
    assert_eq!(html.matches("type=\"checkbox\"").count(), 2);
    assert_eq!(html.matches("disabled=").count(), 2);
    assert_eq!(html.matches("checked=").count(), 1);
}

#[test]
fn markdown_alignment_is_restricted_to_safe_values() {
    let html = crate::utils::render_markdown("| L | C | R |\n|:--|:-:|--:|\n| A | B | C |");
    for alignment in ["left", "center", "right"] {
        assert_eq!(html.matches(&format!("text-align: {alignment}")).count(), 2);
    }
    let raw = crate::utils::sanitize_html(
        r#"<table><tr><td style="text-align: left; position: fixed">X</td></tr></table><input type="file" onclick="bad()">"#,
    );
    assert!(!raw.contains("style=") && !raw.contains("file") && !raw.contains("onclick"));
    assert!(raw.contains("disabled="));
}

#[test]
fn footnote_links_match_namespaced_targets() {
    let html = crate::utils::render_markdown("See[^1].\n\n[^1]: Note");
    assert!(
        html.contains("href=\"#md-1\"") && html.contains("id=\"md-1\""),
        "{html}"
    );
}
