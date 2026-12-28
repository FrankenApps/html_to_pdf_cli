//! Tests which files are treated as markdown.

use std::fs;

use tempfile::tempdir;

use crate::common::{Pdf, run_successfully};

#[test]
fn all_markdown_extensions_are_supported() {
    let directory = tempdir().unwrap();

    for input in ["a.MD", "b.markdown"] {
        fs::write(directory.path().join(input), "[link](https://example.com)").unwrap();
        run_successfully(directory.path(), &["-i", input, "-o", "result.pdf", "pdf"]);

        // The markup would be displayed as text if the file was not treated as markdown.
        let pdf = Pdf::read(&directory.path().join("result.pdf"));
        assert!(pdf.contains("(https://example.com/)"), "{input}");
    }
}
