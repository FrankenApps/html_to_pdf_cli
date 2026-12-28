use std::path::PathBuf;

/// Represents command-line options that are globally available.
#[cfg_attr(feature = "cli", derive(clap::Parser))]
pub struct GlobalOptions {
    /// The CSS markup that should be used when displaying the document. Only supported for markdown.
    #[cfg_attr(feature = "cli", arg(long))]
    pub css: Option<String>,

    /// The path to a custom stylesheet that should be used when displaying the document. Only
    /// supported for markdown.
    #[cfg_attr(feature = "cli", arg(long))]
    pub css_path: Option<PathBuf>,

    /// The file that should be converted.
    ///
    /// Relative and absolute paths are supported.
    #[cfg_attr(
        feature = "cli",
        arg(short, long, value_name = "INPUT", required = true)
    )]
    pub input: PathBuf,

    /// The optional path to which the converted file should be written to.
    ///
    /// Relative and absolute paths are supported. If the path is omitted, the
    /// converted file will be placed in the same directory as the input if possible.
    #[cfg_attr(feature = "cli", arg(short, long, value_name = "OUTPUT"))]
    pub output: Option<PathBuf>,
}
