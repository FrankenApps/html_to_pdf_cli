//! Tests converting HTML to PDF.

use std::fs;
#[cfg(not(feature = "standalone"))]
use std::{net::TcpListener, process::Command};

use tempfile::tempdir;

use crate::common::{Pdf, file_names, run, run_successfully};

/// A minimal HTML document.
const HTML: &str = "<!DOCTYPE html><html><body><h1>Heading</h1></body></html>";

/// Converts [HTML] with additional `args` and returns the page size in millimeters.
fn page_size(args: &[&str]) -> (u32, u32) {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("a.html"), HTML).unwrap();

    run_successfully(directory.path(), &[&["-i", "a.html", "pdf"], args].concat());
    Pdf::read(&directory.path().join("a.pdf")).page_size()
}

#[test]
fn format_determines_the_page_size() {
    assert_eq!(page_size(&["--format", "A4"]), (210, 297));
    assert_eq!(page_size(&["--format", "a6"]), (105, 148));
}

#[test]
fn format_can_be_combined_with_the_orientation() {
    assert_eq!(
        page_size(&["--format", "A4", "--orientation", "landscape"]),
        (297, 210)
    );
}

#[test]
fn custom_page_size() {
    assert_eq!(
        page_size(&["--paper-width", "10cm", "--paper-height", "200 mm"]),
        (100, 200)
    );
}

#[test]
fn format_conflicts_with_a_custom_page_size() {
    let directory = tempdir().unwrap();
    let args = [
        "-i",
        "a.html",
        "pdf",
        "--format",
        "A4",
        "--paper-width",
        "1in",
    ];

    let output = run(directory.path(), &args);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn file_name_with_special_characters() {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("Größe #1 100%.html"), HTML).unwrap();

    run_successfully(directory.path(), &["-i", "Größe #1 100%.html", "pdf"]);
    Pdf::read(&directory.path().join("Größe #1 100%.pdf"));
}

#[test]
fn other_encodings_than_utf8_are_supported() {
    let directory = tempdir().unwrap();
    let drawing_instructions = |charset: &str, heading: &[u8]| {
        let head = format!(r#"<!DOCTYPE html><html><head><meta charset="{charset}"></head>"#);
        let html = [
            head.as_bytes(),
            b"<body><h1>",
            heading,
            b"</h1></body></html>",
        ]
        .concat();
        fs::write(directory.path().join("a.html"), html).unwrap();

        run_successfully(directory.path(), &["-i", "a.html", "pdf"]);
        Pdf::read(&directory.path().join("a.pdf")).drawing_instructions()
    };

    assert_eq!(
        drawing_instructions("iso-8859-1", b"Gr\xF6\xDFe"),
        drawing_instructions("utf-8", "Größe".as_bytes())
    );
}

#[cfg(not(feature = "standalone"))]
#[test]
fn installed_browser_is_used_by_default() {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("a.html"), HTML).unwrap();
    // The conversion can only fail if this file is used instead of another browser.
    let browser = directory.path().join("not-a-browser");
    fs::write(&browser, "").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_html_to_pdf_cli"))
        .args(["-i", "a.html", "pdf"])
        .current_dir(directory.path())
        .env("CHROME", &browser)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
}

#[cfg(not(feature = "standalone"))]
#[test]
fn omit_background_removes_the_default_background() {
    let directory = tempdir().unwrap();
    // Chromium paints the default background of pages with a dark color scheme.
    let html = HTML.replace("<html>", r#"<html style="color-scheme: dark">"#);
    fs::write(directory.path().join("a.html"), html).unwrap();

    let has_background = |args: &[&str]| {
        let default_args = ["-i", "a.html", "pdf", "--print-background-graphics"];
        run_successfully(directory.path(), &[&default_args, args].concat());
        Pdf::read(&directory.path().join("a.pdf"))
            .drawing_instructions()
            // Fills a rectangle.
            .contains(" re\nf\n")
    };

    assert!(has_background(&[]));
    assert!(!has_background(&["--omit-background"]));
}

#[cfg(not(feature = "standalone"))]
#[test]
fn timeout_limits_the_time_for_loading_the_document() {
    let directory = tempdir().unwrap();
    // Connections are established, but there is never a response.
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let script = format!(
        r#"<script src="http://{}/a.js"></script>"#,
        server.local_addr().unwrap()
    );
    fs::write(directory.path().join("a.html"), HTML.to_string() + &script).unwrap();

    let output = run(directory.path(), &["-i", "a.html", "pdf", "--timeout", "3"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("within 3 seconds"), "{stderr}");
    assert!(stderr.contains("--timeout"), "{stderr}");
    assert_eq!(file_names(directory.path()), ["a.html"]);
}

#[cfg(not(feature = "standalone"))]
#[test]
fn timeout_limits_the_time_for_printing_the_document() {
    let directory = tempdir().unwrap();
    let script = "<script>addEventListener('beforeprint', () => { while (true) {} })</script>";
    fs::write(directory.path().join("a.html"), HTML.to_string() + script).unwrap();

    let output = run(directory.path(), &["-i", "a.html", "pdf", "--timeout", "3"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("within 3 seconds"), "{stderr}");
    assert!(stderr.contains("--timeout"), "{stderr}");
}

#[test]
fn css_options_are_rejected() {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("a.html"), HTML).unwrap();
    fs::write(directory.path().join("a.css"), "").unwrap();

    for css in [["--css", "h1 { color: red; }"], ["--css-path", "a.css"]] {
        let args = [&["-i", "a.html"], &css[..], &["pdf"]].concat();
        let output = run(directory.path(), &args);

        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stderr).contains(css[0]));
        assert_eq!(file_names(directory.path()), ["a.css", "a.html"]);
    }
}

#[test]
fn missing_input_is_an_error() {
    let directory = tempdir().unwrap();

    let output = run(directory.path(), &["-i", "missing.html", "pdf"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing.html"));
    assert!(file_names(directory.path()).is_empty());
}
