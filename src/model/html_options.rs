use crate::model::MarkdownFlavor;

/// Represents the command-line options for converting markdown
/// to HTML.
#[cfg_attr(feature = "cli", derive(clap::Parser))]
pub struct HtmlOptions {
    /// The markdown flavor of the input(s).
    #[cfg_attr(feature = "cli", arg(default_value = "common-mark", long))]
    pub markdown_flavor: MarkdownFlavor,

    /// Controls whether local images and the stylesheet should be directly embedded in the
    /// generated output file.
    ///
    /// Images are converted to base64 data URIs. Links to other files are not changed.
    ///
    /// **Default:** `false`
    #[cfg_attr(feature = "cli", clap(long, action))]
    pub self_contained: bool,
}
