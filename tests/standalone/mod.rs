//! Tests creating PDF documents without a browser.

use std::fs;

use tempfile::tempdir;

use crate::common::{Pdf, file_names, run, run_successfully, sample};

#[test]
fn unsupported_options_are_rejected() {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("a.md"), "# Heading").unwrap();

    for (args, option) in [
        (&["--page-ranges", "1"][..], "page_ranges"),
        (&["--scale", "0.5"], "scale"),
        (&["--display-header-footer"], "display_header_footer"),
        (&["--chromium-path", "chrome"], "chromium_path"),
    ] {
        let output = run(directory.path(), &[&["-i", "a.md", "pdf"], args].concat());
        assert_eq!(output.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(option), "{stderr}");
        assert_eq!(file_names(directory.path()), ["a.md"]);
    }
}

#[test]
fn code_is_rendered() {
    let directory = tempdir().unwrap();
    // The default monospace font of some systems can not be embedded.
    fs::write(directory.path().join("a.md"), "`a`\n\n```\nb\n```").unwrap();

    run_successfully(directory.path(), &["-i", "a.md", "pdf"]);
    Pdf::read(&directory.path().join("a.pdf")).drawing_instructions();
}

#[test]
fn local_images_are_displayed() {
    let directory = tempdir().unwrap();
    fs::create_dir(directory.path().join("images")).unwrap();
    for name in ["minimal.png", "minimal.svg"] {
        fs::copy(
            sample("images").join(name),
            directory.path().join("images").join(name),
        )
        .unwrap();
    }

    let size = |html: &str| {
        fs::write(directory.path().join("a.html"), html).unwrap();
        let output = run_successfully(directory.path(), &["-i", "a.html", "pdf"]);
        assert!(
            output.stdout.is_empty() && output.stderr.is_empty(),
            "{output:?}"
        );
        fs::metadata(directory.path().join("a.pdf")).unwrap().len()
    };

    let html = "<!DOCTYPE html><html><body><p>Text</p>";
    let size_without_images = size(html);
    for name in ["minimal.png", "minimal.svg"] {
        let html = format!(r#"{html}<img src="images/{name}" width="50" height="50">"#);
        assert!(size(&html) > size_without_images, "{name}");
    }
}

#[test]
fn remote_images_cause_a_warning() {
    let directory = tempdir().unwrap();
    fs::write(
        directory.path().join("a.md"),
        "![a](https://example.com/a.png)",
    )
    .unwrap();

    let output = run_successfully(directory.path(), &["-i", "a.md", "pdf"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("https://example.com/a.png"), "{stderr}");
}

#[test]
fn css_page_size_is_only_used_if_requested() {
    let directory = tempdir().unwrap();
    let css = "@page { size: 100mm 200mm }";
    fs::write(directory.path().join("a.md"), "# Heading").unwrap();
    fs::write(
        directory.path().join("b.html"),
        format!("<!DOCTYPE html><style>{css}</style><p>Text</p>"),
    )
    .unwrap();

    let page_size = |args: &[&str]| {
        run_successfully(directory.path(), &[&["-o", "a.pdf"], args].concat());
        Pdf::read(&directory.path().join("a.pdf")).page_size()
    };
    let letter = (216, 279);

    assert_eq!(page_size(&["-i", "b.html", "pdf"]), letter);
    assert_eq!(
        page_size(&["-i", "b.html", "pdf", "--use-css-page-size"]),
        (100, 200)
    );
    assert_eq!(
        page_size(&["-i", "a.md", "--css", css, "pdf", "--use-css-page-size"]),
        (100, 200)
    );
    assert_eq!(
        page_size(&["-i", "a.md", "pdf", "--use-css-page-size"]),
        letter
    );
}
