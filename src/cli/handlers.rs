use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::exit,
};

use tempfile::TempPath;

use crate::{
    converter::{convert_html_to_pdf, convert_markdown_to_html},
    model::{GlobalOptions, HtmlOptions, PdfOptions, Stylesheet},
};

/// Handles the invocation of the `html` subcommand.
///
/// Converts the markdown input file to HTML. The output is written next to the input file
/// if no output path is specified. An existing file is overwritten unless it is the input file.
///
/// # Exits
/// If the conversion fails, an error is printed and the **process is terminated** with exit
/// code `1`.
pub fn handle_html_conversion(options: &HtmlOptions, global_options: &GlobalOptions) {
    let html_output_path = output_path(global_options, "html");

    let markdown = fs::read_to_string(global_options.input.clone()).unwrap_or_else(|err| {
        eprintln!(
            "Failed to open input file (at path: {:?}): {}",
            global_options.input.to_str(),
            err
        );
        exit(1);
    });

    let stylesheet = if let Some(path) = &global_options.css_path {
        Some(Stylesheet::from_file(path).unwrap_or_else(|err| {
            eprintln!(
                "Failed to read Stylesheet (at path: {:?}): {}",
                path.to_str(),
                err
            );
            exit(1);
        }))
    } else {
        global_options
            .css
            .as_ref()
            .map(|css| Stylesheet::inline(css.as_str()))
    };

    let mut document_base_directory = global_options.input.clone();
    document_base_directory.pop();

    let html = convert_markdown_to_html(
        markdown.as_str(),
        &document_title(&global_options.input),
        options.markdown_flavor,
        stylesheet.as_ref(),
        options.self_contained,
        Some(&document_base_directory),
        true,
    );

    fs::write(html_output_path.clone(), html).unwrap_or_else(|err| {
        eprintln!(
            "Failed to write to output file (path: {:?}): {}",
            html_output_path.to_str(),
            err
        );
        exit(1);
    });
}

/// Handles the invocation of the `pdf` subcommand.
///
/// Input files with the extension `md` or `markdown` are treated as markdown and all other files
/// as HTML. The case of the extension is ignored.
///
/// The output is written next to the input file if no output path is specified. An existing
/// file is overwritten unless it is the input file.
///
/// Links to local files in a markdown document are replaced by their relative path, because
/// they would not work on other computers.
///
/// The [css](GlobalOptions::css) and [css_path](GlobalOptions::css_path) options are only
/// supported for markdown. Specifying them for HTML is an error.
///
/// # Exits
/// If the conversion fails, an error is printed and the **process is terminated** with exit
/// code `1`.
pub fn handle_pdf_conversion(options: &PdfOptions, global_options: &GlobalOptions) {
    // HTML is used as fallback.
    if !is_markdown(&global_options.input) {
        handle_html_to_pdf_conversion(options, global_options);
    } else {
        let html_options = HtmlOptions {
            markdown_flavor: options.markdown_flavor,
            // TODO: Consider enabling this in order to get rid of the intermediary file.
            //self_contained: true,
            self_contained: true,
        };

        handle_markdown_to_pdf_conversion(options, &html_options, global_options);
    }
}

/// Handles converting HTML to PDF using the provided command-line options.
fn handle_html_to_pdf_conversion(options: &PdfOptions, global_options: &GlobalOptions) {
    if global_options.css.is_some() || global_options.css_path.is_some() {
        eprintln!(
            "The options --css and --css-path are only supported for markdown. Add the styles to the HTML file instead."
        );
        exit(1);
    }

    let pdf_output_path = output_path(global_options, "pdf");

    check_readable(&global_options.input).unwrap_or_else(|err| {
        eprintln!(
            "Failed to open input file (at path: {:?}): {}",
            global_options.input.to_str(),
            err
        );
        exit(1);
    });

    let pdf = convert_html_to_pdf(&global_options.input, options).unwrap_or_else(|err| {
        eprintln!("Failed to convert HTML to PDF: {}", err);
        exit(1);
    });

    fs::write(&pdf_output_path, pdf).unwrap_or_else(|err| {
        eprintln!(
            "Failed to write to output file (path: {:?}): {}",
            pdf_output_path.to_str(),
            err
        );
        exit(1);
    });
}

/// Handles converting markdown to PDF using the provided command-line options.
fn handle_markdown_to_pdf_conversion(
    pdf_options: &PdfOptions,
    html_options: &HtmlOptions,
    global_options: &GlobalOptions,
) {
    let pdf_output_path = output_path(global_options, "pdf");

    let markdown = fs::read_to_string(global_options.input.clone()).unwrap_or_else(|err| {
        eprintln!(
            "Failed to open input file (at path: {:?}): {}",
            global_options.input.to_str(),
            err
        );
        exit(1);
    });

    let stylesheet = if let Some(path) = &global_options.css_path {
        Some(Stylesheet::from_file(path).unwrap_or_else(|err| {
            eprintln!(
                "Failed to read Stylesheet (at path: {:?}): {}",
                path.to_str(),
                err
            );
            exit(1);
        }))
    } else {
        global_options
            .css
            .as_ref()
            .map(|css| Stylesheet::inline(css.as_str()))
    };

    let mut document_base_directory = global_options.input.clone();
    document_base_directory.pop();

    let html = convert_markdown_to_html(
        markdown.as_str(),
        &document_title(&global_options.input),
        html_options.markdown_flavor,
        stylesheet.as_ref(),
        html_options.self_contained,
        Some(&document_base_directory),
        false,
    );

    let temp_html_path = write_temporary_html(&html, &global_options.input).unwrap_or_else(|err| {
        eprintln!("Failed to write intermittent HTML file to disk: {}", err);
        exit(1);
    });

    let conversion_result = convert_html_to_pdf(&temp_html_path, pdf_options);

    // The file must be removed before handling errors, because destructors do not run on exit.
    if let Err(err) = temp_html_path.close() {
        eprintln!("Failed to remove intermittent HTML file: {}", err);
    }

    let pdf = conversion_result.unwrap_or_else(|err| {
        eprintln!("Failed to convert intermittent HTML to PDF: {}", err);
        exit(1);
    });

    fs::write(pdf_output_path.clone(), pdf).unwrap_or_else(|err| {
        eprintln!(
            "Failed to write to output file (path: {:?}): {}",
            pdf_output_path.to_str(),
            err
        );
        exit(1);
    });
}

/// Checks whether the file at the given `path` is a markdown document based on its extension.
fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|extension| {
        extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
    })
}

/// Checks that a file which is loaded by Chromium can be read.
///
/// The content is not validated, because Chromium supports other encodings than UTF-8.
///
/// # Errors
/// Returns an error if the file can not be opened or if the `path` refers to a directory.
fn check_readable(path: &Path) -> std::io::Result<()> {
    // Chromium would print a list of the files in a directory.
    if fs::metadata(path)?.is_dir() {
        return Err(std::io::ErrorKind::IsADirectory.into());
    }

    fs::File::open(path).map(|_| ())
}

/// Gets the path to which the converted file should be written.
///
/// If no output is specified, this is the path of the input file with the given `extension`.
///
/// # Exits
/// If the input file would be overwritten, an error is printed and the **process is terminated**
/// with exit code `1`.
fn output_path(global_options: &GlobalOptions, extension: &str) -> PathBuf {
    let output = global_options
        .output
        .clone()
        .unwrap_or_else(|| global_options.input.with_extension(extension));

    if is_same_file(&global_options.input, &output) {
        eprintln!(
            "The output would overwrite the input file (at path: {:?}). Specify a different path using --output.",
            global_options.input.to_str()
        );
        exit(1);
    }

    output
}

/// Checks whether both paths refer to the same existing file, e.g. because one of them is a
/// symbolic link.
fn is_same_file(first: &Path, second: &Path) -> bool {
    match (fs::canonicalize(first), fs::canonicalize(second)) {
        (Ok(first), Ok(second)) => first == second,
        _ => false,
    }
}

/// Derives the title of a converted document from the name of the `input` file.
fn document_title(input: &Path) -> String {
    input
        .file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Writes the given `html` to a uniquely named file next to the `input` file.
///
/// The file is removed when the returned [TempPath] is closed or dropped.
fn write_temporary_html(html: &str, input: &Path) -> std::io::Result<TempPath> {
    // The parent of a plain file name is an empty path.
    let directory = match input.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };

    let mut file = tempfile::Builder::new()
        .prefix(&format!("{}_temp_", document_title(input)))
        .suffix(".html")
        .tempfile_in(directory)?;
    file.write_all(html.as_bytes())?;

    Ok(file.into_temp_path())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_title_is_the_file_name_without_extension() {
        assert_eq!(document_title(Path::new("a/b.c.md")), "b.c");
        assert_eq!(document_title(Path::new("")), "");
    }

    #[test]
    fn markdown_is_detected_by_the_extension() {
        for path in ["a.md", "a.MD", "a.markdown", "b/a.html.Markdown"] {
            assert!(is_markdown(Path::new(path)), "{path}");
        }
        for path in ["a.html", "a.md.html", "a.txt", "md", ".md", ""] {
            assert!(!is_markdown(Path::new(path)), "{path}");
        }
    }

    #[test]
    fn only_existing_files_are_readable() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("a.html");
        assert!(check_readable(&path).is_err());
        assert!(check_readable(directory.path()).is_err());

        // This is not valid UTF-8.
        fs::write(&path, b"Gr\xF6\xDFe").unwrap();
        assert!(check_readable(&path).is_ok());
    }

    #[test]
    fn different_paths_of_the_same_file_are_detected() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("a.html");
        let other_path = directory.path().join("b.html");
        fs::write(&path, "").unwrap();

        assert!(is_same_file(&path, &path));
        assert!(is_same_file(&path, &directory.path().join("./a.html")));
        // Files that do not exist can not be overwritten.
        assert!(!is_same_file(&path, &other_path));
        assert!(!is_same_file(&other_path, &other_path));

        fs::write(&other_path, "").unwrap();
        assert!(!is_same_file(&path, &other_path));

        #[cfg(unix)]
        {
            let link = directory.path().join("link.html");
            std::os::unix::fs::symlink(&path, &link).unwrap();
            assert!(is_same_file(&path, &link));
        }
    }

    #[test]
    fn temporary_html_is_unique_and_removed() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("a.md");

        let first = write_temporary_html("first", &input).unwrap();
        let second = write_temporary_html("second", &input).unwrap();
        assert_ne!(first.to_path_buf(), second.to_path_buf());
        assert_eq!(first.parent(), Some(directory.path()));
        assert_eq!(fs::read_to_string(&first).unwrap(), "first");
        assert_eq!(fs::read_to_string(&second).unwrap(), "second");

        first.close().unwrap();
        drop(second);
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
    }
}
