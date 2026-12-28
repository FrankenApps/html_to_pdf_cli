use std::{error::Error, fmt, path::PathBuf};

/// Represents a CSS stylesheet.
#[derive(Clone, Debug)]
pub struct Stylesheet {
    /// Stores the content of the stylesheet as UTF-8 encoded text.
    content: String,

    /// Stores the optional path of the stylesheet file.
    ///
    /// This will be [None] for in-memory CSS styles.
    path: Option<PathBuf>,
}

impl Stylesheet {
    /// Gets the CSS content of this [Stylesheet].
    pub(crate) fn content(&self) -> String {
        self.content.to_string()
    }

    /// Creates a new [Stylesheet] based on the CSS file located
    /// under the given `path`.
    ///
    /// # Errors
    /// Returns a [StylesheetCreationError] if the file does not exist or is not valid UTF-8.
    pub fn from_file(path: &PathBuf) -> Result<Self, StylesheetCreationError> {
        let css = std::fs::read_to_string(path).map_err(|e| {
            StylesheetCreationError::new(format!("Failed to read CSS from file: {}", e).as_str())
        })?;

        let css_path = std::fs::canonicalize(path).map_err(|e| {
            StylesheetCreationError::new(format!("Invalid Path to CSS file: {}", e).as_str())
        })?;

        Ok(Self {
            content: css,
            path: Some(css_path),
        })
    }

    /// Creates a new inline [Stylesheet].
    pub fn inline(content: &str) -> Self {
        Self {
            content: content.to_string(),
            path: None,
        }
    }

    /// Gets the optional path where the [Stylesheet] is located on the disk.
    pub(crate) fn path(&self) -> Option<PathBuf> {
        self.path.clone()
    }
}

/// Represents an [Error] that may occur while creating a new [Stylesheet] instance.
#[derive(Debug)]
pub struct StylesheetCreationError {
    /// Stores a description of what went wrong.
    message: String,
}

impl StylesheetCreationError {
    /// Creates a new instance of a [StylesheetCreationError].
    pub(crate) fn new(message: &str) -> Self {
        Self {
            message: message.to_string(),
        }
    }
}

impl Error for StylesheetCreationError {}

impl fmt::Display for StylesheetCreationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Failed to create Stylesheet: {}", self.message)
    }
}
