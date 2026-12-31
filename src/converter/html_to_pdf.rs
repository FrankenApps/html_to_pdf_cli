use std::path::{Path, PathBuf};

use headless_chrome::{
    Browser, LaunchOptions,
    browser::{default_executable, transport::ConnectionClosed},
    types::PrintToPdfOptions,
    util::Timeout,
};
use url::Url;

use crate::{
    ConversionError,
    model::{Orientation, PdfOptions},
};

/// Converts the HTML file at the given `html_path` to a PDF document.
///
/// Chromium loads the file itself, so all encodings that are supported by it can be used.
///
/// # Errors
/// Returns an error if Chromium can not be started, a file does not exist or Chromium is
/// not able to load or print the document within the specified timeout.
pub(crate) fn convert_html_file_to_pdf(
    html_path: &Path, // TODO: Remove once standalone HTML is supported.
    options: &PdfOptions,
) -> Result<Vec<u8>, ConversionError> {
    // A compatible build is downloaded if there is neither a path nor an installed browser.
    let browser_path = options
        .chromium_path
        .clone()
        .or_else(|| default_executable().ok());

    let launch_options = LaunchOptions::default_builder()
        .headless(true)
        .path(browser_path)
        .sandbox(true)
        // This also limits the duration of each call, e.g. for printing the document.
        .idle_browser_timeout(options.timeout)
        .build()
        .map_err(|err| ConversionError::Browser(err.into()))?;

    let pdf_options = build_print_options(options)?;
    let url = file_url(html_path).map_err(|source| ConversionError::ReadInput {
        path: html_path.to_path_buf(),
        source,
    })?;

    // TODO: In the future when it is possible to embed everything into a single .html file,
    // directly load the HTML string instead of the file.
    /* let pdf = tab
    .navigate_to(format!("data:text/html,{}", html).as_str())?
    .wait_until_navigated()?
    .print_to_pdf(Some(pdf_options))?; */

    let print = || {
        let browser = Browser::new(launch_options)?;
        browser.set_default_timeout(options.timeout);

        let tab = browser.new_tab()?;
        tab.set_default_timeout(options.timeout);
        if options.omit_background {
            tab.set_transparent_background_color()?;
        }

        tab.navigate_to(url.as_str())?
            .wait_until_navigated()?
            .print_to_pdf(Some(pdf_options))
    };

    print().map_err(|err| {
        let timeout = options.timeout;
        if err.is::<Timeout>() {
            ConversionError::BrowserTimeout { timeout }
        } else if err.is::<ConnectionClosed>() {
            // The connection is also closed if a call (e.g. for printing) exceeds the timeout.
            ConversionError::BrowserDisconnected { timeout }
        } else {
            ConversionError::Browser(err.into())
        }
    })
}

/// Creates the `file://` URL of the file at the given `path`.
///
/// Characters with a special meaning in URLs (e.g. `#`, `?` or `%`) are percent-encoded.
///
/// # Errors
/// Returns an error if the file does not exist.
fn file_url(path: &Path) -> Result<Url, std::io::Error> {
    let absolute_path = std::fs::canonicalize(path)?;

    Url::from_file_path(&absolute_path).map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("{absolute_path:?} can not be represented as a URL"),
        )
    })
}

/// Translates the given [PdfOptions] to the options which are passed to Chromium.
///
/// # Errors
/// Returns an error if a header or footer template can not be read.
fn build_print_options(options: &PdfOptions) -> Result<PrintToPdfOptions, ConversionError> {
    let read_template = |path: &Option<PathBuf>| {
        path.as_ref()
            .map(|path| {
                std::fs::read_to_string(path).map_err(|source| ConversionError::ReadTemplate {
                    path: path.clone(),
                    source,
                })
            })
            .transpose()
    };
    let footer_template = read_template(&options.footer_template_file)?;
    let header_template = read_template(&options.header_template_file)?;

    let page_ranges = if options.page_ranges.is_empty() {
        None
    } else {
        Some(options.page_ranges.clone())
    };

    // An explicit format takes precedence over a custom paper size.
    let (paper_width, paper_height) = match options.format {
        Some(format) => {
            let (width, height) = format.dimensions();
            (Some(width), Some(height))
        }
        None => (options.paper_width, options.paper_height),
    };

    Ok(PrintToPdfOptions {
        display_header_footer: Some(options.display_header_footer),
        footer_template,
        header_template,
        landscape: Some(options.orientation == Orientation::Landscape),
        margin_bottom: Some(options.margin.bottom.to_inches()),
        margin_left: Some(options.margin.left.to_inches()),
        margin_right: Some(options.margin.right.to_inches()),
        margin_top: Some(options.margin.top.to_inches()),
        page_ranges,
        paper_height: paper_height.map(|length| length.to_inches()),
        paper_width: paper_width.map(|length| length.to_inches()),
        prefer_css_page_size: Some(options.use_css_page_size),
        print_background: Some(options.print_background_graphics),
        scale: Some(options.scale),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Length, Margin, PaperFormat};

    /// Returns the paper width and height in inches that are passed to Chromium.
    fn paper_size(options: &PdfOptions) -> (Option<f64>, Option<f64>) {
        let options = build_print_options(options).unwrap();
        (options.paper_width, options.paper_height)
    }

    #[test]
    fn file_urls_are_percent_encoded() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("c# 100%.html");
        std::fs::write(&path, "").unwrap();

        let url = file_url(&path).unwrap();
        assert!(url.as_str().ends_with("/c%23%20100%25.html"), "{url}");
        assert_eq!(
            url.to_file_path().unwrap().canonicalize().unwrap(),
            path.canonicalize().unwrap()
        );
    }

    #[test]
    fn file_url_of_a_missing_file_is_an_error() {
        assert!(file_url(Path::new("does/not/exist.html")).is_err());
    }

    #[test]
    fn format_determines_the_paper_size() {
        let options = PdfOptions {
            format: Some(PaperFormat::A4),
            ..Default::default()
        };

        let (width, height) = paper_size(&options);
        assert!((width.unwrap() - 210.0 / 25.4).abs() < 1e-9);
        assert!((height.unwrap() - 297.0 / 25.4).abs() < 1e-9);
    }

    #[test]
    fn custom_paper_size_is_used_without_a_format() {
        let options = PdfOptions {
            paper_width: Some(Length::from_inches(5.0)),
            paper_height: Some(Length::from_inches(6.0)),
            ..Default::default()
        };

        let (width, height) = paper_size(&options);
        assert!((width.unwrap() - 5.0).abs() < 1e-9);
        assert!((height.unwrap() - 6.0).abs() < 1e-9);
    }

    #[test]
    fn paper_size_defaults_to_the_browser_default() {
        assert_eq!(paper_size(&PdfOptions::default()), (None, None));
    }

    #[test]
    fn margins_are_passed_for_each_side() {
        let [left, top, right, bottom] = [1.0, 2.0, 3.0, 4.0].map(Length::from_inches);
        let options = build_print_options(&PdfOptions {
            margin: Margin::from_ltrb(left, top, right, bottom),
            ..Default::default()
        })
        .unwrap();

        let actual = [
            options.margin_left,
            options.margin_top,
            options.margin_right,
            options.margin_bottom,
        ];
        assert_eq!(
            actual.map(|margin| margin.unwrap().round()),
            [1.0, 2.0, 3.0, 4.0]
        );
    }

    #[test]
    fn missing_template_file_is_an_error() {
        let options = PdfOptions {
            header_template_file: Some("does/not/exist.html".into()),
            ..Default::default()
        };

        assert!(build_print_options(&options).is_err());
    }
}
