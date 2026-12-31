use std::{error::Error, fmt, io, path::PathBuf, time::Duration};

use crate::model::StylesheetCreationError;

/// Represents an [Error] that may occur while converting a document.
///
/// The underlying error is available as the [source](Error::source) if there is one.
#[derive(Debug)]
#[non_exhaustive]
pub enum ConversionError {
    /// The browser could not be started or was not able to load or print the document.
    Browser(Box<dyn Error + Send + Sync>),

    /// The connection to the browser was closed, because it was terminated or because it did
    /// not respond within the `timeout`.
    BrowserDisconnected {
        /// The time after which the connection is closed if the browser does not respond.
        timeout: Duration,
    },

    /// The browser did not respond within the `timeout`.
    BrowserTimeout {
        /// The time after which waiting for the browser was canceled.
        timeout: Duration,
    },

    /// A stylesheet was specified for a HTML document.
    CssNotSupported,

    /// No font is installed, so the text of the document can not be displayed.
    ///
    /// This only occurs if the `standalone` feature is enabled.
    NoFonts,

    /// An option was specified which is not supported by the `standalone` feature.
    OptionNotSupported {
        /// The name of the option in [PdfOptions](crate::model::PdfOptions).
        option: &'static str,
    },

    /// The converted file would overwrite the input file.
    OutputOverwritesInput {
        /// The path of the input file.
        path: PathBuf,
    },

    /// The input file could not be read.
    ReadInput {
        /// The path of the input file.
        path: PathBuf,
        /// The reason why the file could not be read.
        source: io::Error,
    },

    /// The stylesheet could not be read.
    ReadStylesheet {
        /// The path of the stylesheet.
        path: PathBuf,
        /// The reason why the stylesheet could not be read.
        source: StylesheetCreationError,
    },

    /// The template for the header or footer could not be read.
    ReadTemplate {
        /// The path of the template.
        path: PathBuf,
        /// The reason why the template could not be read.
        source: io::Error,
    },

    /// The document could not be rendered without a browser.
    Render(Box<dyn Error + Send + Sync>),

    /// The converted file could not be written.
    WriteOutput {
        /// The path of the converted file.
        path: PathBuf,
        /// The reason why the file could not be written.
        source: io::Error,
    },

    /// The temporary HTML file, which is required for converting markdown to PDF, could not be
    /// written.
    WriteTemporaryFile(io::Error),
}

impl Error for ConversionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConversionError::Browser(source) | ConversionError::Render(source) => {
                Some(source.as_ref())
            }
            ConversionError::ReadStylesheet { source, .. } => Some(source),
            ConversionError::ReadInput { source, .. }
            | ConversionError::ReadTemplate { source, .. }
            | ConversionError::WriteOutput { source, .. }
            | ConversionError::WriteTemporaryFile(source) => Some(source),
            ConversionError::BrowserDisconnected { .. }
            | ConversionError::BrowserTimeout { .. }
            | ConversionError::CssNotSupported
            | ConversionError::NoFonts
            | ConversionError::OptionNotSupported { .. }
            | ConversionError::OutputOverwritesInput { .. } => None,
        }
    }
}

impl fmt::Display for ConversionError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConversionError::Browser(_) => {
                write!(f, "Failed to print the document using the browser")
            }
            ConversionError::BrowserDisconnected { timeout } => write!(
                f,
                "The browser was closed or did not respond within {} seconds",
                timeout.as_secs_f64()
            ),
            ConversionError::BrowserTimeout { timeout } => write!(
                f,
                "The browser did not respond within {} seconds",
                timeout.as_secs_f64()
            ),
            ConversionError::CssNotSupported => {
                write!(f, "Stylesheets can only be applied to markdown documents")
            }
            ConversionError::NoFonts => write!(f, "No font was found for displaying text"),
            ConversionError::OptionNotSupported { option } => {
                write!(
                    f,
                    "The option {option:?} is only supported when using Chromium"
                )
            }
            ConversionError::OutputOverwritesInput { path } => {
                write!(f, "The output would overwrite the input file {path:?}")
            }
            ConversionError::ReadInput { path, .. } => {
                write!(f, "Failed to read the input file {path:?}")
            }
            ConversionError::ReadStylesheet { path, .. } => {
                write!(f, "Failed to read the stylesheet {path:?}")
            }
            ConversionError::ReadTemplate { path, .. } => {
                write!(f, "Failed to read the header or footer template {path:?}")
            }
            ConversionError::Render(_) => write!(f, "Failed to render the document"),
            ConversionError::WriteOutput { path, .. } => {
                write!(f, "Failed to write the output file {path:?}")
            }
            ConversionError::WriteTemporaryFile(_) => {
                write!(f, "Failed to write the temporary HTML file")
            }
        }
    }
}
