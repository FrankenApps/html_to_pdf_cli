//! Tests images in the generated PDF.

use std::ffi::OsStr;

use tempfile::tempdir;

use crate::common::{Pdf, run_successfully, sample};

#[test]
fn images() {
    let directory = tempdir().unwrap();
    let input = sample("markdown/images.md");
    let mut args = vec![OsStr::new("-i"), input.as_os_str()];
    args.extend(["-o", "images.pdf", "pdf", "--format", "A4"].map(OsStr::new));

    run_successfully(directory.path(), &args);
    let pdf = Pdf::read(&directory.path().join("images.pdf"));
    assert_eq!(pdf.page_size(), (210, 297));
    // Draws an image or another external object.
    assert!(pdf.drawing_instructions().contains(" Do\n"));
}
