/// Converts HTML to PDF using Chromium.
mod html_to_pdf;
pub(crate) use html_to_pdf::*;

/// Converts markdown to HTML and embeds the referenced images.
mod markdown_to_html;
pub(crate) use markdown_to_html::*;
