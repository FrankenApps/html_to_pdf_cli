/// Converts HTML to PDF using Chromium.
#[cfg(not(feature = "standalone"))]
mod html_to_pdf;
#[cfg(not(feature = "standalone"))]
pub(crate) use html_to_pdf::*;

// Features can not remove dependencies, so this one is compiled, but not used.
#[cfg(feature = "standalone")]
use headless_chrome as _;

/// Converts HTML to PDF without a browser.
#[cfg(feature = "standalone")]
mod standalone;
#[cfg(feature = "standalone")]
pub(crate) use standalone::*;

/// Converts markdown to HTML and embeds the referenced images.
mod markdown_to_html;
pub(crate) use markdown_to_html::*;
