//! Converts markdown and HTML documents to PDF, and markdown documents to HTML.
//!
//! This library contains the implementation of the `html_to_pdf_cli` command-line tool. PDF
//! documents are printed using [Chromium](https://www.chromium.org/Home/), of which a
//! compatible build is downloaded on the first use if no supported browser is installed.
//!
//! The entry points are [handle_html_conversion] and [handle_pdf_conversion]. They return a
//! [ConversionError] if the conversion fails.
//!
//! # Features
//! * `cli`: Allows parsing the option types in [model] using [clap](https://docs.rs/clap). It is
//!   required by the command-line tool, but not needed when only the library is used.
//! * `standalone`: Creates PDF documents using [Fulgur](https://docs.rs/fulgur) instead of
//!   Chromium. No browser is required, but the documents look different and not all options are
//!   supported. This applies to all crates which use this library in the same program.
//!
//! # Examples
//! ```no_run
//! use html_to_pdf_cli::{
//!     handle_pdf_conversion,
//!     model::{GlobalOptions, Length, Margin, PaperFormat, PdfOptions},
//! };
//!
//! let global_options = GlobalOptions {
//!     css: Some("h1 { color: red; }".to_string()),
//!     css_path: None,
//!     input: "document.md".into(),
//!     output: Some("document.pdf".into()),
//! };
//! let pdf_options = PdfOptions {
//!     format: Some(PaperFormat::A4),
//!     margin: Margin::circumferential(Length::from_centimeters(2.5)),
//!     ..Default::default()
//! };
//!
//! handle_pdf_conversion(&pdf_options, &global_options)?;
//! # Ok::<(), html_to_pdf_cli::ConversionError>(())
//! ```

#![warn(missing_docs, clippy::missing_docs_in_private_items)]

/// Contains helper types and methods for interacting with the
/// command-line interface.
pub(crate) mod cli {
    /// Contains methods for invoking subcommands.
    pub(crate) mod handlers;

    /// Contains methods for parsing custom values retrieved
    /// from the command-line interface.
    #[cfg(feature = "cli")]
    pub(crate) mod parsers;
}

/// Handles the actual conversion between document formats.
mod converter;

/// Contains the error that may occur while converting a document.
mod error;

/// Contains types used for interacting with the converter.
pub mod model;

pub use cli::handlers::*;
pub use error::ConversionError;
