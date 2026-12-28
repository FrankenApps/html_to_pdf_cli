//! Tests styling the generated HTML.

use std::fs;

use tempfile::tempdir;

use crate::common::run_successfully;

#[test]
fn css_is_added_to_the_document() {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("a.md"), "# Heading").unwrap();
    fs::write(directory.path().join("a.css"), "h1 { color: red; }").unwrap();

    // The CSS options must be specified before the subcommand.
    let convert = |css: [&str; 2], args: &[&str]| {
        let args = [&["-i", "a.md"], &css[..], &["html"], args].concat();
        run_successfully(directory.path(), &args);
        fs::read_to_string(directory.path().join("a.html")).unwrap()
    };
    let style = "<style>h1 { color: red; }</style>\n</head>";

    assert!(convert(["--css", "h1 { color: red; }"], &[]).contains(style));
    assert!(convert(["--css-path", "a.css"], &["--self-contained"]).contains(style));
    assert!(convert(["--css-path", "a.css"], &[]).contains("/a.css\">\n</head>"));
}
