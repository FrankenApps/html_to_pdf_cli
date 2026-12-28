//! Tests links in the generated HTML.

use std::fs;

use tempfile::tempdir;

use crate::common::run_successfully;

#[test]
fn links_are_kept() {
    let directory = tempdir().unwrap();
    fs::create_dir(directory.path().join("directory")).unwrap();
    fs::write(directory.path().join("b.md"), "# Heading").unwrap();
    fs::write(
        directory.path().join("a.md"),
        "[directory](./directory) [section](#section) [file](b.md) [missing](missing.md)",
    )
    .unwrap();

    let output = run_successfully(
        directory.path(),
        &["-i", "a.md", "html", "--self-contained"],
    );
    let html = fs::read_to_string(directory.path().join("a.html")).unwrap();
    for uri in ["./directory", "#section", "b.md", "missing.md"] {
        assert!(html.contains(&format!(r#"href="{uri}""#)), "{uri}");
    }

    // Only missing images are worth a warning.
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("WARNING"), "{stdout}");
}
