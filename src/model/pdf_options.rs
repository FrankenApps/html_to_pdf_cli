use std::{path::PathBuf, time::Duration};

#[cfg(feature = "cli")]
use crate::cli::parsers::{parse_html_scale, parse_margin, parse_timeout};
use crate::model::{Length, Margin, MarkdownFlavor, Orientation, PaperFormat};

/// Represents the command-line options for converting markdown
/// to PDF.
///
/// The [Default] implementation uses the default values of the command-line interface with
/// the exception of the `margin`, which is zero.
#[cfg_attr(feature = "cli", derive(clap::Parser))]
pub struct PdfOptions {
    /// The optional path to a compatible installation of
    /// [Chromium](https://www.chromium.org/Home/).
    ///
    /// If no path is given, the browser specified by the `CHROME` environment variable or an
    /// installed version of Chrome, Chromium or Edge is used. If there is none, a compatible
    /// portable build is downloaded on the first use and reused afterwards.
    #[cfg_attr(feature = "cli", clap(long, action))]
    pub chromium_path: Option<PathBuf>,

    /// Controls whether to show the header and footer (either the default header and footer)
    /// or a templated variant.
    ///
    /// **Default:** `false`
    #[cfg_attr(feature = "cli", clap(long, action))]
    pub display_header_footer: bool,

    /// The path to a HTML footer template that will be injected into the PDF when printing.
    ///
    /// Remember to specify `--display-header-footer` when the templated footer should be shown on the PDF.
    ///
    /// Supported values for injecting data are `date`, `pageNumber`, `title`, `totalPages`, `url`. The element into
    /// which the value should be injected must be annotated with the affiliated `class` name.
    ///
    /// Loading resources like images or stylesheets from an URI is not supported. Images must be
    /// base64 encoded and inline styles must be used.
    ///
    /// ### Example
    ///
    /// ```html
    /// <style>
    /// span {
    ///     color: blue;
    ///     font-size: 3cm;
    /// }
    /// </style>
    /// <span>Date:&nbsp;</span>
    /// <span class="date"></span>
    /// ```
    #[cfg_attr(feature = "cli", arg(long))]
    pub footer_template_file: Option<PathBuf>,

    /// The paper format. When specified the format takes precedence over `--paper-width` and `--paper-height`.
    #[cfg_attr(feature = "cli", arg(ignore_case = true, long, value_enum, conflicts_with_all = ["paper_height", "paper_width", "use_css_page_size"]))]
    pub format: Option<PaperFormat>,

    /// The path to a HTML header template that will be injected into the PDF when printing.
    ///
    /// Remember to specify `--display-header-footer` when the templated header should be shown on the PDF.
    ///
    /// Supported values for injecting data are `date`, `pageNumber`, `title`, `totalPages`, `url`. The element into
    /// which the value should be injected must be annotated with the affiliated `class` name.
    ///
    /// Loading resources like images or stylesheets from an URI is not supported. Images must be
    /// base64 encoded and inline styles must be used.
    ///
    /// ### Example
    ///
    /// ```html
    /// <style>
    /// span {
    ///     color: blue;
    ///     font-size: 3cm;
    /// }
    /// </style>
    /// <span>Date:&nbsp;</span>
    /// <span class="date"></span>
    /// ```
    #[cfg_attr(feature = "cli", arg(long))]
    pub header_template_file: Option<PathBuf>,

    /// The margin between the edges of the page and the content.
    ///
    /// The margin can be specified in different formats and with several units.
    ///
    /// * A single value (e.g. `2.5cm`) is interpreted as a circumferential margin.
    ///
    /// * Two values separated by a comma (e.g. `1in,1.2in`) are interpreted as a
    ///   vertical and a horizontal margin.
    ///
    /// * Four values separated by a comma (e.g. `20mm,20mm,20mm,25mm`) are interpreted
    ///   as different margin values for the left, top, right and bottom sides.
    ///
    /// If no unit is given inches are assumed.
    ///
    /// Supported units are:
    /// * `mm`: Millimeters
    /// * `cm`: Centimeters
    /// * `dm`: Decimeters
    /// * `m`: Meters
    /// * `in`: Inches
    /// * `ft`: Feet
    ///
    /// **Default:** `2.5cm`
    #[cfg_attr(feature = "cli", arg(long, value_parser = parse_margin, default_value="2.5cm"))]
    pub margin: Margin,

    /// The markdown flavor of the input(s).
    ///
    /// This value is ignored if the input is HTML instead of markdown.
    #[cfg_attr(feature = "cli", arg(default_value = "common-mark", long))]
    pub markdown_flavor: MarkdownFlavor,

    /// Hides the default background of the page and allows generating a transparent PDF.
    ///
    /// This only affects the background that is chosen by the browser (e.g. for pages with a
    /// dark `color-scheme`). Backgrounds that are specified using CSS are still printed when
    /// `--print-background-graphics` is given.
    #[cfg_attr(feature = "cli", clap(long, action))]
    pub omit_background: bool,

    /// The orientation of the printed page.
    #[cfg_attr(feature = "cli", arg(long, value_enum, default_value_t=Orientation::default()))]
    pub orientation: Orientation,

    /// The pages or page ranges to print.
    ///
    /// For example this could be `1-3, 7, 12-102`.
    ///
    /// **Default:** An _empty string_ which means all pages are printed.
    #[cfg_attr(feature = "cli", arg(default_value = "", long))]
    pub page_ranges: String,

    /// The height of the paper onto which the page is printed.
    ///
    /// If no unit is given inches are assumed.
    ///
    /// A sample value would be `29.7 cm`.
    ///
    /// Supported units are:
    /// * `mm`: Millimeters
    /// * `cm`: Centimeters
    /// * `dm`: Decimeters
    /// * `m`: Meters
    /// * `in`: Inches
    /// * `ft`: Feet
    ///
    /// May only be specified when `--format` is omitted.
    #[cfg_attr(feature = "cli", arg(long, conflicts_with_all = ["format", "use_css_page_size"]))]
    pub paper_height: Option<Length>,

    /// The width of the paper onto which the page is printed.
    ///
    /// If no unit is given inches are assumed.
    ///
    /// A sample value would be `210 mm`.
    ///
    /// Supported units are:
    /// * `mm`: Millimeters
    /// * `cm`: Centimeters
    /// * `dm`: Decimeters
    /// * `m`: Meters
    /// * `in`: Inches
    /// * `ft`: Feet
    ///
    /// May only be specified when `--format` is omitted.
    #[cfg_attr(feature = "cli", arg(long, conflicts_with_all = ["format", "use_css_page_size"]))]
    pub paper_width: Option<Length>,

    /// When specified background graphics which may be present on the HTML page are taken
    /// into account when printing to PDF.
    #[cfg_attr(feature = "cli", clap(long, action))]
    pub print_background_graphics: bool,

    /// Scales the rendering of the web page.
    ///
    /// The value must be between `0.1` and `2`.
    ///
    /// **Default:** `1`
    #[cfg_attr(feature = "cli", clap(default_value_t=1f64, long, value_parser = parse_html_scale))]
    pub scale: f64,

    /// The time to wait for the browser in seconds.
    ///
    /// The limit applies separately to each step, e.g. loading the document and printing it.
    /// Higher values may be required for large documents or slow computers. Downloading and
    /// starting the browser is not affected.
    ///
    /// **Default:** `60`
    #[cfg_attr(feature = "cli", arg(long, value_name = "SECONDS", value_parser = parse_timeout, default_value = "60"))]
    pub timeout: Duration,

    /// Prioritizes a CSS `@page` size over the optionally specified `--format`, `--paper-width` or
    /// `--paper-height` arguments.
    ///
    /// **Default:** `false`
    #[cfg_attr(feature = "cli", clap(long, action, conflicts_with_all=["format", "paper_height", "paper_width"]))]
    pub use_css_page_size: bool,
}

impl Default for PdfOptions {
    fn default() -> Self {
        Self {
            chromium_path: None,
            display_header_footer: false,
            footer_template_file: None,
            format: None,
            header_template_file: None,
            margin: Margin::default(),
            markdown_flavor: MarkdownFlavor::default(),
            omit_background: false,
            orientation: Orientation::default(),
            page_ranges: String::new(),
            paper_height: None,
            paper_width: None,
            print_background_graphics: false,
            scale: 1f64,
            timeout: Duration::from_secs(60),
            use_css_page_size: false,
        }
    }
}

#[cfg(all(test, feature = "cli"))]
mod tests {
    use super::*;

    #[test]
    fn default_values_match_the_command_line_interface() {
        let parsed = <PdfOptions as clap::Parser>::parse_from(["pdf"]);

        assert_eq!(PdfOptions::default().scale, 1.0);
        assert_eq!(PdfOptions::default().scale, parsed.scale);
        assert_eq!(PdfOptions::default().timeout, Duration::from_secs(60));
        assert_eq!(PdfOptions::default().timeout, parsed.timeout);
    }
}
