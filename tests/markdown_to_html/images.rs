//! Tests images in the generated HTML.

use std::{ffi::OsStr, fs};

use tempfile::tempdir;

use crate::common::{run_successfully, sample};

#[test]
fn images() {
    let directory = tempdir().unwrap();
    let input = sample("markdown/images.md");
    let convert = |args: &[&str]| {
        let mut all_args = vec![OsStr::new("-i"), input.as_os_str()];
        all_args.extend(["-o", "images.html", "html"].map(OsStr::new));
        all_args.extend(args.iter().map(OsStr::new));
        run_successfully(directory.path(), &all_args);
        fs::read_to_string(directory.path().join("images.html")).unwrap()
    };

    let linked = convert(&[]);
    assert!(linked.contains(r#"src="../images/test_image.png""#));
    assert!(linked.contains(r#"src="../images/test_image.svg""#));

    let embedded = convert(&["--self-contained"]);
    assert!(!embedded.contains("../images/"));
    assert!(embedded.contains(r#"src="data:image/png;base64,"#));
    assert!(embedded.contains(r#"src="data:image/svg+xml;base64,"#));
    // Hosted images are not downloaded.
    assert!(embedded.contains(r#"src="https://upload.wikimedia.org/"#));
}

#[test]
fn missing_images_cause_a_warning() {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("a.md"), "![missing](missing.png)").unwrap();

    let output = run_successfully(
        directory.path(),
        &["-i", "a.md", "html", "--self-contained"],
    );
    let html = fs::read_to_string(directory.path().join("a.html")).unwrap();
    assert!(html.contains(r#"src="missing.png""#));

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.matches("WARNING").count(), 1, "{stdout}");
    assert!(stdout.contains("missing.png"));
}
