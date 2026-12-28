//! Tests links in the generated PDF.

use std::fs;

use tempfile::tempdir;

use crate::common::{Pdf, run_successfully};

#[test]
fn only_links_to_websites_are_kept() {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("b.txt"), "content").unwrap();
    fs::write(
        directory.path().join("a.md"),
        "[file](b.txt) [web](https://example.com) [missing](c.txt) [empty]()",
    )
    .unwrap();

    run_successfully(directory.path(), &["-i", "a.md", "pdf"]);
    let pdf = Pdf::read(&directory.path().join("a.pdf"));
    assert!(pdf.contains("(https://example.com/)"));
    // The location of the document must not be part of the PDF.
    assert!(!pdf.contains("file://"));
}
