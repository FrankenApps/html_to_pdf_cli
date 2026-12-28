//! Tests where the converted file is written to.

use std::fs;

use tempfile::tempdir;

use crate::common::{file_names, run};

#[test]
fn input_is_never_overwritten() {
    for (input, args) in [
        ("a.html", &["-i", "a.html", "html"][..]),
        ("a.md", &["-i", "a.md", "-o", "./a.md", "html"]),
        ("a.md", &["-i", "a.md", "-o", "a.md", "pdf"]),
        ("a.html", &["-i", "a.html", "-o", "a.html", "pdf"]),
        ("a.pdf", &["-i", "a.pdf", "pdf"]),
    ] {
        let directory = tempdir().unwrap();
        fs::write(directory.path().join(input), "content").unwrap();

        let output = run(directory.path(), args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("would overwrite the input"), "{stderr}");

        assert_eq!(file_names(directory.path()), [input]);
        assert_eq!(
            fs::read_to_string(directory.path().join(input)).unwrap(),
            "content"
        );
    }
}
