//! Tests styling the generated PDF.

use std::fs;

use tempfile::tempdir;

use crate::common::{Pdf, run_successfully};

#[test]
fn css_is_applied() {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("a.md"), "# Heading").unwrap();

    // The CSS options must be specified before the subcommand.
    let has_red_text = |css: &[&str]| {
        run_successfully(directory.path(), &[&["-i", "a.md"], css, &["pdf"]].concat());
        Pdf::read(&directory.path().join("a.pdf"))
            .drawing_instructions()
            .contains("1 0 0 rg")
    };

    assert!(!has_red_text(&[]));
    assert!(has_red_text(&["--css", "h1 { color: #f00; }"]));
}
