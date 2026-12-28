use std::{path::PathBuf, sync::Arc};

use base64::{Engine as _, engine::general_purpose};
use comrak::{
    Arena,
    html::dangerous_url,
    nodes::{AstNode, NodeCode, NodeValue},
};
use mime_guess::mime;
use percent_encoding::percent_decode_str;
use url::Url;

use crate::model::{MarkdownFlavor, Stylesheet};

/// Converts a markdown [str] slice to [HTML](https://en.wikipedia.org/wiki/HTML).
///
/// The result is a complete HTML document which uses the given `title`.
///
/// If the document should be `self_contained`, all local images are embedded. Relative paths
/// may be relative to the `document_base_directory`.
///
/// Unless `keep_local_links` is set, links that would not work on other computers are replaced
/// by text.
pub(crate) fn convert_markdown_to_html(
    markdown: &str,
    title: &str,
    flavor: MarkdownFlavor,
    css: Option<&Stylesheet>,
    self_contained: bool,
    document_base_directory: Option<&PathBuf>,
    keep_local_links: bool,
) -> String {
    let mut options = comrak::Options::default();

    if matches!(flavor, MarkdownFlavor::GithubFlavored) {
        options.extension.autolink = true;
        options.extension.footnotes = true;
        options.extension.strikethrough = true;
        options.extension.table = true;
        options.extension.tasklist = true;
    }

    // HTML markup is displayed as text.
    options.render.escape = true;

    // This is needed for images with a data-URI, because only some formats are allowed
    // otherwise. It also allows dangerous links, so they have to be removed separately.
    options.render.r#unsafe = true;
    options.extension.link_url_rewriter = Some(Arc::new(remove_dangerous_url));

    if self_contained {
        options.extension.image_url_rewriter = Some(Arc::new(|url: &str| {
            embed_local_image(url, document_base_directory).unwrap_or_else(|| url.to_string())
        }));
    }

    let arena = Arena::new();
    let root = comrak::parse_document(&arena, markdown, &options);
    if !keep_local_links {
        replace_local_links(&arena, root);
    }

    let mut body = String::new();
    comrak::format_html(root, &options, &mut body).expect("Writing to a string can not fail");
    let css = css.map(|stylesheet| css_markup(stylesheet, self_contained));

    wrap_in_document(&body, title, css.as_deref().unwrap_or_default())
}

/// Wraps the given `body` markup in a complete HTML document with the given `title`.
///
/// The `css` markup is added to the end of the `head` element.
fn wrap_in_document(body: &str, title: &str, css: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>{}</title>
{}</head>
<body>
{}</body>
</html>
"#,
        escape_html(title),
        css,
        body
    )
}

/// Escapes all characters with a special meaning in HTML text and attribute values.
fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Replaces the `url` of a link with an empty one if opening it may be dangerous, e.g.
/// because it executes a script.
fn remove_dangerous_url(url: &str) -> String {
    if dangerous_url(url) {
        String::new()
    } else {
        url.to_string()
    }
}

/// Replaces all links to local files in the document with the given `root` by their text and
/// relative path.
///
/// Links without a valid target are replaced by their text only. Otherwise they would refer
/// to the location of the document on this computer.
fn replace_local_links<'a>(arena: &'a Arena<'a>, root: &'a AstNode<'a>) {
    let links: Vec<_> = root
        .descendants()
        .filter(|node| matches!(node.data().value, NodeValue::Link(_)))
        .collect();

    for link in links {
        let url = match &link.data().value {
            NodeValue::Link(target) => target.url.clone(),
            _ => continue,
        };

        if !local_path_candidates(&url, None).is_empty() {
            if is_relative(&url) {
                add_path(arena, link, &url);
            }
            replace_by_children(link);
        } else if url.is_empty() || dangerous_url(&url) {
            replace_by_children(link);
        }
    }
}

/// Checks whether the given `url` of a local file is a relative path.
fn is_relative(url: &str) -> bool {
    !url.starts_with(['/', '\\']) && Url::parse(url) == Err(url::ParseError::RelativeUrlWithoutBase)
}

/// Adds the path to which the `url` refers to the text of the `link`.
fn add_path<'a>(arena: &'a Arena<'a>, link: &'a AstNode<'a>, url: &str) {
    let path = percent_decode_str(url).decode_utf8_lossy().into_owned();
    let new_node = |value: NodeValue| &*arena.alloc(value.into());

    // The path should not be repeated if it already is the text of the link.
    let children: Vec<_> = link.children().collect();
    let is_path = match children.as_slice() {
        [] => true,
        [child] => match &child.data().value {
            NodeValue::Text(text) => *text == path || *text == url,
            NodeValue::Code(code) => code.literal == path || code.literal == url,
            _ => false,
        },
        _ => false,
    };

    let code = new_node(NodeValue::Code(NodeCode::new(path)));
    if is_path {
        children.iter().for_each(|child| child.detach());
        link.append(code);
    } else {
        link.append(new_node(NodeValue::Text(" (".into())));
        link.append(code);
        link.append(new_node(NodeValue::Text(")".into())));
    }
}

/// Replaces the given `node` by its children.
fn replace_by_children<'a>(node: &'a AstNode<'a>) {
    let children: Vec<_> = node.children().collect();
    for child in children {
        node.insert_before(child);
    }
    node.detach();
}

/// Converts a local image referenced by either an absolute or relative path or a `file://`
/// URI to a base64 data-URI.
///
/// The result is [None] if the `url` does not refer to a local file or if the file can not
/// be read. A warning is printed in the latter case.
fn embed_local_image(url: &str, document_base_directory: Option<&PathBuf>) -> Option<String> {
    let paths = local_path_candidates(url, document_base_directory);

    let Some(path) = paths.iter().find(|path| path.is_file()) else {
        if !paths.is_empty() && !paths.iter().any(|path| path.exists()) {
            println!(
                "WARNING: File {:?} was not found when attempting to embed it into the document.",
                url
            );
        }
        return None;
    };

    let data = match std::fs::read(path) {
        Ok(data) => data,
        Err(err) => {
            println!(
                "WARNING: File {:?} could not be read when attempting to embed it into the document: {}",
                url, err
            );
            return None;
        }
    };
    let base64 = general_purpose::STANDARD.encode(&data);

    // Debatable whether the application/octet-stream fallback is better than erroring here.
    let mime_guess = mime_guess::from_path(path).first_or(mime::APPLICATION_OCTET_STREAM);

    // Fragments may be used to refer to a part of the image (e.g. of an SVG).
    let fragment = url.find('#').map_or("", |index| &url[index..]);

    Some(format!("data:{mime_guess};base64,{base64}{fragment}"))
}

/// Gets the paths of the local files to which the given `uri` may refer in order of
/// their priority.
///
/// Relative URIs are resolved based on the working directory first and based on the
/// `document_base_directory` second.
///
/// The result is empty if the `uri` does not refer to another local file.
fn local_path_candidates(uri: &str, document_base_directory: Option<&PathBuf>) -> Vec<PathBuf> {
    // References to the document itself.
    if uri.is_empty() || uri.starts_with('#') {
        return Vec::new();
    }

    let working_directory = std::env::current_dir().ok();
    let document_directory = document_base_directory.and_then(|path| path.canonicalize().ok());

    [working_directory, document_directory]
        .into_iter()
        .flatten()
        .filter_map(|directory| {
            let base_url = Url::from_directory_path(directory).ok()?;
            let url = base_url.join(uri).ok()?;

            // On Windows a different host (e.g. `//example.com/a.png`) would be interpreted as
            // a network share.
            if url.scheme() != "file" || url.host() != base_url.host() {
                return None;
            }
            url.to_file_path().ok()
        })
        .collect()
}

/// Creates the markup for adding the given `css` to the `head` element of a document.
///
/// Stylesheets that were loaded from a file are only linked unless the document should be
/// `self_contained`.
fn css_markup(css: &Stylesheet, self_contained: bool) -> String {
    match css.path() {
        Some(css_path) if !self_contained => {
            let css_url =
                Url::from_file_path(css_path).expect("Failed to convert css path to a URL.");
            format!(
                "<link rel=\"stylesheet\" href=\"{}\">\n",
                escape_html(css_url.as_str())
            )
        }
        _ => format!("<style>{}</style>\n", css.content()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Converts the given CommonMark `markdown` without embedding any images.
    fn convert(markdown: &str, css: Option<&Stylesheet>) -> String {
        convert_markdown_to_html(
            markdown,
            "Title",
            MarkdownFlavor::CommonMark,
            css,
            false,
            None,
            true,
        )
    }

    #[test]
    fn output_is_a_complete_document() {
        let html = convert("# Größe", None);

        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains(r#"<meta charset="utf-8">"#));
        assert!(html.contains("<title>Title</title>"));
        assert!(html.contains("<body>\n<h1>Größe</h1>\n</body>"));
    }

    #[test]
    fn title_is_escaped() {
        let html = wrap_in_document("", "a <b> & c", "");
        assert!(html.contains("<title>a &lt;b&gt; &amp; c</title>"));
    }

    #[test]
    fn tables_require_the_github_flavor() {
        let table = "| a |\n|---|\n| b |";
        let convert_with =
            |flavor| convert_markdown_to_html(table, "Title", flavor, None, false, None, true);

        assert!(!convert_with(MarkdownFlavor::CommonMark).contains("<table>"));
        assert!(convert_with(MarkdownFlavor::GithubFlavored).contains("<table>"));
    }

    #[test]
    fn inline_css_is_added_to_the_head() {
        let css = Stylesheet::inline("h1 > a { color: red; }");
        let html = convert("# Heading", Some(&css));

        assert!(html.contains("<style>h1 > a { color: red; }</style>\n</head>"));
    }

    #[test]
    fn css_file_is_linked_unless_self_contained() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("a #1.css");
        std::fs::write(&path, "h1 { color: red; }").unwrap();
        let css = Stylesheet::from_file(&path).unwrap();

        let linked = convert("# Heading", Some(&css));
        assert!(linked.contains(r#"<link rel="stylesheet" href="file:///"#));
        assert!(linked.contains("/a%20%231.css\">\n</head>"));
        assert!(!linked.contains("<style>"));

        let embedded = convert_markdown_to_html(
            "# Heading",
            "Title",
            MarkdownFlavor::CommonMark,
            Some(&css),
            true,
            None,
            true,
        );
        assert!(embedded.contains("<style>h1 { color: red; }</style>\n</head>"));
        assert!(!embedded.contains("<link"));
    }

    /// Converts the given CommonMark `markdown` which is located in `directory` and embeds the
    /// images.
    fn convert_self_contained(markdown: &str, directory: &tempfile::TempDir) -> String {
        convert_markdown_to_html(
            markdown,
            "Title",
            MarkdownFlavor::CommonMark,
            None,
            true,
            Some(&directory.path().to_path_buf()),
            true,
        )
    }

    /// Embeds the image with the given `url` in a document which is located in `directory`.
    fn embed(url: &str, directory: &tempfile::TempDir) -> Option<String> {
        embed_local_image(url, Some(&directory.path().to_path_buf()))
    }

    #[test]
    fn relative_and_absolute_files_are_embedded() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("a.png");
        std::fs::write(&path, "data").unwrap();

        let mut urls = vec![
            "a.png".to_string(),
            "./missing/../a.png".to_string(),
            Url::from_file_path(&path).unwrap().to_string(),
        ];
        // Absolute Windows paths are not valid URIs.
        if cfg!(unix) {
            urls.push(path.to_str().unwrap().to_string());
        }

        for url in urls {
            assert_eq!(
                embed(&url, &directory).as_deref(),
                Some("data:image/png;base64,ZGF0YQ=="),
                "{url}"
            );
        }
    }

    #[test]
    fn files_with_special_characters_are_embedded() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("Größe & 1.png"), "data").unwrap();

        for url in ["<Größe & 1.png>", "Gr%C3%B6%C3%9Fe%20&amp;%201.png"] {
            let html = convert_self_contained(&format!("![image]({url})"), &directory);
            assert!(
                html.contains(r#"<img src="data:image/png;base64,ZGF0YQ==" alt="image" />"#),
                "{html}"
            );
        }
    }

    #[test]
    fn fragments_of_embedded_files_are_kept() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("a.svg"), "data").unwrap();

        assert_eq!(
            embed("a.svg#icon", &directory).as_deref(),
            Some("data:image/svg+xml;base64,ZGF0YQ==#icon")
        );
    }

    #[test]
    fn other_images_are_not_changed() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::create_dir(directory.path().join("directory")).unwrap();

        for url in [
            "",
            "#section",
            "directory",
            "./directory/",
            "missing.png",
            "https://example.com/a.png",
            "//example.com/a.png",
            "data:image/png;base64,ZGF0YQ==",
            "data:image/svg+xml;base64,ZGF0YQ==",
        ] {
            assert_eq!(embed(url, &directory), None, "{url}");

            let markdown = format!("![image]({url})");
            let expected = format!(r#"<img src="{url}" alt="image" />"#);
            assert!(convert(&markdown, None).contains(&expected), "{url}");
            assert!(
                convert_self_contained(&markdown, &directory).contains(&expected),
                "{url}"
            );
        }
        assert_eq!(embed("https://[invalid", &directory), None);
    }

    #[test]
    fn links_are_not_changed() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("a.png"), "data").unwrap();

        for url in [
            "a.png",
            "#section",
            "https://example.com/?a=1",
            "mailto:someone@example.com",
        ] {
            let html = convert_self_contained(&format!("[link]({url})"), &directory);
            assert!(
                html.contains(&format!(r#"<a href="{url}">link</a>"#)),
                "{html}"
            );
        }
    }

    #[test]
    fn dangerous_links_are_removed() {
        for url in [
            "javascript:alert(1)",
            "JavaScript:alert(1)",
            "vbscript:a",
            "data:text/html,a",
            "file:///a",
        ] {
            let html = convert(&format!("[link]({url})"), None);
            assert!(html.contains(r#"<a href="">link</a>"#), "{html}");
        }

        // Browsers ignore whitespace and control characters unless they are encoded.
        for url in ["java&#10;script:alert(1)", "&#1;javascript:alert(1)"] {
            let html = convert(&format!("[link]({url})"), None).to_lowercase();
            assert!(
                !html.contains('\u{1}') && !html.contains("java\n"),
                "{html}"
            );
            assert!(html.contains("%0") || html.contains(r#"href="""#), "{html}");
        }
    }

    #[test]
    fn html_markup_is_displayed_as_text() {
        let html = convert("<div>block</div>\n\nan <b>inline</b> tag", None);

        assert!(html.contains("&lt;div&gt;block&lt;/div&gt;"), "{html}");
        assert!(html.contains("&lt;b&gt;inline&lt;/b&gt;"), "{html}");
    }

    #[test]
    fn github_flavor_supports_all_extensions() {
        let html = convert_markdown_to_html(
            "- [x] task\n\n~~deleted~~ https://example.com note[^1]\n\n[^1]: Footnote",
            "Title",
            MarkdownFlavor::GithubFlavored,
            None,
            false,
            None,
            true,
        );

        for expected in [
            r#"<input type="checkbox""#,
            "<del>deleted</del>",
            r#"<a href="https://example.com">"#,
            r#"class="footnotes""#,
        ] {
            assert!(html.contains(expected), "{expected}: {html}");
        }
    }

    /// Converts the given CommonMark `markdown` without keeping links to local files.
    fn convert_without_local_links(markdown: &str) -> String {
        convert_markdown_to_html(
            markdown,
            "Title",
            MarkdownFlavor::CommonMark,
            None,
            true,
            None,
            false,
        )
    }

    #[test]
    fn local_links_are_replaced_by_their_relative_path() {
        for (markdown, expected) in [
            (
                "[*my* file](../a%20b.md)",
                "<em>my</em> file (<code>../a b.md</code>)",
            ),
            ("[a](a.md#b)", "a (<code>a.md#b</code>)"),
            ("[docs](directory/)", "docs (<code>directory/</code>)"),
            ("[a.md](a.md)", "<code>a.md</code>"),
            ("[`a.md`](a.md)", "<code>a.md</code>"),
            ("[](a.md)", "<code>a.md</code>"),
            // There is no relative path.
            ("[*a*](/b/a.md)", "<em>a</em>"),
            ("[*a*](file:///b/a.md)", "<em>a</em>"),
        ] {
            let html = convert_without_local_links(markdown);
            assert!(html.contains(&format!("<p>{expected}</p>")), "{html}");
        }
    }

    #[test]
    fn links_without_a_target_are_replaced_by_their_text() {
        for url in ["", "javascript:alert(1)"] {
            let html = convert_without_local_links(&format!("[*link*]({url})"));
            assert!(html.contains("<p><em>link</em></p>"), "{html}");
        }
    }

    #[test]
    fn other_links_are_kept_without_local_links() {
        for url in ["https://example.com", "mailto:a@example.com", "#a"] {
            let html = convert_without_local_links(&format!("[link]({url})"));
            assert!(
                html.contains(&format!(r#"<a href="{url}">link</a>"#)),
                "{html}"
            );
        }
    }

    #[test]
    fn only_references_to_other_files_are_local() {
        for uri in [
            "",
            "#section",
            "https://example.com/a.png",
            "//example.com/a.png",
        ] {
            assert!(local_path_candidates(uri, None).is_empty(), "{uri}");
        }
        assert_eq!(local_path_candidates("a.png", None).len(), 1);
    }
}
