//! The command-line interface for converting markdown or HTML documents to PDF.

#![warn(missing_docs, clippy::missing_docs_in_private_items)]

use std::{error::Error, process::ExitCode};

use clap::{Parser, Subcommand};

use html_to_pdf_cli::{
    ConversionError, handle_html_conversion, handle_pdf_conversion,
    model::{GlobalOptions, HtmlOptions, PdfOptions},
};

/// Describes the program and how PDF documents are created.
#[cfg(not(feature = "standalone"))]
const LONG_ABOUT: &str = "A tool for converting markdown or HTML documents to PDF.
Typically Chromium is used to render the provided or intermittent HTML document to PDF.";

/// Describes the program and how PDF documents are created.
#[cfg(feature = "standalone")]
const LONG_ABOUT: &str = "A tool for converting markdown or HTML documents to PDF.
This is the standalone version, which does not require a browser. It neither runs scripts nor
loads files from the internet, and does not support all options.";

/// Represents the command-line interface.
#[derive(Parser)]
#[command(
    about = "A tool for converting markdown or HTML documents to PDF.",
    long_about = LONG_ABOUT,
    version
)]
struct Cli {
    /// Stores the chosen subcommand variant.
    #[command(subcommand)]
    command: Commands,

    /// Stores command-line options which are globally available.
    #[command(flatten)]
    options: GlobalOptions,
}

/// Represents the available subcommands.
#[derive(Subcommand)]
enum Commands {
    /// Converts markdown to HTML.
    Html(HtmlOptions),

    /// Converts markdown or HTML to PDF.
    Pdf(PdfOptions),
}

/// Parses the command-line arguments and runs the chosen subcommand.
fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Commands::Html(options) => handle_html_conversion(&options, &cli.options),
        Commands::Pdf(options) => handle_pdf_conversion(&options, &cli.options),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{}", describe_error(&err));
            ExitCode::FAILURE
        }
    }
}

/// Describes the given `error` including its causes and how it can be avoided.
fn describe_error(error: &ConversionError) -> String {
    let mut description = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        description.push_str(&format!(": {cause}"));
        source = cause.source();
    }

    let hint = match error {
        ConversionError::BrowserDisconnected { .. } | ConversionError::BrowserTimeout { .. } => {
            "Use --timeout to wait longer."
        }
        ConversionError::CssNotSupported => {
            "Add the styles to the HTML file instead of using --css or --css-path."
        }
        ConversionError::NoFonts => "Install fontconfig (on Linux) and at least one font.",
        ConversionError::OptionNotSupported { .. } => {
            "Install html_to_pdf_cli without the standalone feature to use it."
        }
        ConversionError::OutputOverwritesInput { .. } => "Specify a different path using --output.",
        _ => return description,
    };
    format!("{description}. {hint}")
}
