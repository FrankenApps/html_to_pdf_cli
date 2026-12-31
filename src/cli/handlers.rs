#[cfg(not(feature = "standalone"))]
use std::io::Write;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[cfg(not(feature = "standalone"))]
use tempfile::TempPath;

use crate::{
    ConversionError,
    converter::{convert_html_file_to_pdf, convert_markdown_to_html},
    model::{GlobalOptions, HtmlOptions, PdfOptions, Stylesheet},
};

/// Handles the invocation of the `html` subcommand.
///
/// Converts the markdown input file to HTML. The output is written next to the input file
/// if no output path is specified. An existing file is overwritten unless it is the input file.
///
/// # Errors
/// Returns a [ConversionError] if a file can not be read or written, or if the input file would
/// be overwritten.
pub fn handle_html_conversion(
    options: &HtmlOptions,
    global_options: &GlobalOptions,
) -> Result<(), ConversionError> {
    let output_path = output_path(global_options, "html")?;
    let html = convert_markdown_file(global_options, options, true)?;

    write_output(output_path, html.as_bytes())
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
/// # Errors
/// Returns a [ConversionError] if the options are not supported, a file can not be read or
/// written, the input file would be overwritten or if the browser is not able to print the
/// document.
pub fn handle_pdf_conversion(
    options: &PdfOptions,
    global_options: &GlobalOptions,
) -> Result<(), ConversionError> {
    // HTML is used as fallback.
    if is_markdown(&global_options.input) {
        handle_markdown_to_pdf_conversion(options, global_options)
    } else {
        handle_html_to_pdf_conversion(options, global_options)
    }
}

/// Handles converting HTML to PDF using the provided command-line options.
fn handle_html_to_pdf_conversion(
    options: &PdfOptions,
    global_options: &GlobalOptions,
) -> Result<(), ConversionError> {
    if global_options.css.is_some() || global_options.css_path.is_some() {
        return Err(ConversionError::CssNotSupported);
    }

    let output_path = output_path(global_options, "pdf")?;
    check_readable(&global_options.input).map_err(|source| ConversionError::ReadInput {
        path: global_options.input.clone(),
        source,
    })?;
    let pdf = convert_html_file_to_pdf(&global_options.input, options)?;

    write_output(output_path, &pdf)
}

/// Handles converting markdown to PDF using the provided command-line options.
fn handle_markdown_to_pdf_conversion(
    options: &PdfOptions,
    global_options: &GlobalOptions,
) -> Result<(), ConversionError> {
    let html_options = HtmlOptions {
        markdown_flavor: options.markdown_flavor,
        // TODO: Get rid of the intermediary file, because the document does not depend on others.
        self_contained: true,
    };

    let output_path = output_path(global_options, "pdf")?;
    let html = convert_markdown_file(global_options, &html_options, false)?;

    let pdf = print_markdown_document(&html, &global_options.input, options)?;

    write_output(output_path, &pdf)
}

/// Converts the `html` that was created from the markdown file `input` to a PDF document.
#[cfg(not(feature = "standalone"))]
fn print_markdown_document(
    html: &str,
    input: &Path,
    options: &PdfOptions,
) -> Result<Vec<u8>, ConversionError> {
    // The file is removed when the path is dropped.
    let temp_html_path =
        write_temporary_html(html, input).map_err(ConversionError::WriteTemporaryFile)?;

    convert_html_file_to_pdf(&temp_html_path, options)
}

/// Converts the `html` that was created from the markdown file `input` to a PDF document.
#[cfg(feature = "standalone")]
fn print_markdown_document(
    html: &str,
    input: &Path,
    options: &PdfOptions,
) -> Result<Vec<u8>, ConversionError> {
    let path = fs::canonicalize(input).map_err(|source| ConversionError::ReadInput {
        path: input.to_path_buf(),
        source,
    })?;

    crate::converter::convert_html_to_pdf(html, path.parent(), options)
}

/// Converts the markdown input file to a HTML document.
///
/// Unless `keep_local_links` is set, links that would not work on other computers are replaced
/// by text.
///
/// # Errors
/// Returns an error if the input file or the stylesheet can not be read.
fn convert_markdown_file(
    global_options: &GlobalOptions,
    options: &HtmlOptions,
    keep_local_links: bool,
) -> Result<String, ConversionError> {
    let markdown =
        fs::read_to_string(&global_options.input).map_err(|source| ConversionError::ReadInput {
            path: global_options.input.clone(),
            source,
        })?;

    let stylesheet =
        match (&global_options.css_path, &global_options.css) {
            (Some(path), _) => Some(Stylesheet::from_file(path).map_err(|source| {
                ConversionError::ReadStylesheet {
                    path: path.clone(),
                    source,
                }
            })?),
            (None, Some(css)) => Some(Stylesheet::inline(css)),
            (None, None) => None,
        };

    let mut document_base_directory = global_options.input.clone();
    document_base_directory.pop();

    Ok(convert_markdown_to_html(
        &markdown,
        &document_title(&global_options.input),
        options.markdown_flavor,
        stylesheet.as_ref(),
        options.self_contained,
        Some(&document_base_directory),
        keep_local_links,
    ))
}

/// Writes the `content` of the converted file to the given `path`.
///
/// # Errors
/// Returns an error if the file can not be written.
fn write_output(path: PathBuf, content: &[u8]) -> Result<(), ConversionError> {
    fs::write(&path, content).map_err(|source| ConversionError::WriteOutput { path, source })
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
/// # Errors
/// Returns an error if the input file would be overwritten.
fn output_path(
    global_options: &GlobalOptions,
    extension: &str,
) -> Result<PathBuf, ConversionError> {
    let output = global_options
        .output
        .clone()
        .unwrap_or_else(|| global_options.input.with_extension(extension));

    if is_same_file(&global_options.input, &output) {
        return Err(ConversionError::OutputOverwritesInput {
            path: global_options.input.clone(),
        });
    }

    Ok(output)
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
#[cfg(not(feature = "standalone"))]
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

    /// Creates options for converting the `input` file without any styles.
    fn global_options(input: PathBuf) -> GlobalOptions {
        GlobalOptions {
            css: None,
            css_path: None,
            input,
            output: None,
        }
    }

    #[test]
    fn html_conversion_returns_a_result() {
        let directory = tempfile::tempdir().unwrap();
        let html_options = HtmlOptions {
            markdown_flavor: Default::default(),
            self_contained: false,
        };
        let mut options = global_options(directory.path().join("a.md"));
        let convert = |options: &GlobalOptions| handle_html_conversion(&html_options, options);

        assert!(matches!(
            convert(&options),
            Err(ConversionError::ReadInput { path, .. }) if path == options.input
        ));

        fs::write(&options.input, "# Heading").unwrap();
        convert(&options).unwrap();
        assert!(directory.path().join("a.html").is_file());

        options.css_path = Some(directory.path().join("missing.css"));
        assert!(matches!(
            convert(&options),
            Err(ConversionError::ReadStylesheet { .. })
        ));

        options.css_path = None;
        options.output = Some(directory.path().join("missing/a.html"));
        assert!(matches!(
            convert(&options),
            Err(ConversionError::WriteOutput { .. })
        ));

        options.output = Some(options.input.clone());
        assert!(matches!(
            convert(&options),
            Err(ConversionError::OutputOverwritesInput { .. })
        ));
    }

    #[test]
    fn pdf_conversion_returns_errors() {
        let directory = tempfile::tempdir().unwrap();
        let mut options = global_options(directory.path().join("a.html"));
        let mut pdf_options = PdfOptions::default();

        assert!(matches!(
            handle_pdf_conversion(&pdf_options, &options),
            Err(ConversionError::ReadInput { .. })
        ));

        fs::write(&options.input, "").unwrap();
        pdf_options.footer_template_file = Some("missing.html".into());
        let result = handle_pdf_conversion(&pdf_options, &options);
        #[cfg(not(feature = "standalone"))]
        assert!(matches!(
            result,
            Err(ConversionError::ReadTemplate { path, .. }) if path == Path::new("missing.html")
        ));
        #[cfg(feature = "standalone")]
        assert!(matches!(
            result,
            Err(ConversionError::OptionNotSupported {
                option: "footer_template_file"
            })
        ));

        options.css = Some(String::new());
        assert!(matches!(
            handle_pdf_conversion(&pdf_options, &options),
            Err(ConversionError::CssNotSupported)
        ));
    }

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

    #[cfg(not(feature = "standalone"))]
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
