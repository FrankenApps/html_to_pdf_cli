//! Tests the handling of the temporary HTML file.

use std::fs;

use tempfile::tempdir;

use crate::common::{file_names, run, run_successfully};

#[test]
fn removed_after_a_successful_conversion() {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("a.md"), "# Heading").unwrap();
    // Existing files must neither be overwritten nor prevent the conversion.
    fs::write(directory.path().join("a_temp.html"), "existing").unwrap();

    run_successfully(directory.path(), &["-i", "a.md", "pdf"]);
    assert_eq!(
        file_names(directory.path()),
        ["a.md", "a.pdf", "a_temp.html"]
    );
    assert_eq!(
        fs::read_to_string(directory.path().join("a_temp.html")).unwrap(),
        "existing"
    );
}

#[test]
fn removed_after_a_failed_conversion() {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("a.md"), "# Heading").unwrap();

    let output = run(
        directory.path(),
        &["-i", "a.md", "pdf", "--chromium-path", "does/not/exist"],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(file_names(directory.path()), ["a.md"]);
}
