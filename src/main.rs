//! The command-line interface for converting markdown or HTML documents to PDF.

#![warn(missing_docs, clippy::missing_docs_in_private_items)]

use clap::{Parser, Subcommand};

use html_to_pdf_cli::{
    handle_html_conversion, handle_pdf_conversion,
    model::{GlobalOptions, HtmlOptions, PdfOptions},
};

/// Represents the command-line interface.
#[derive(Parser)]
#[command(
    about = "A tool for converting markdown or HTML documents to PDF.",
    long_about = r#"A tool for converting markdown or HTML documents to PDF.
Typically Chromium is used to render the provided or intermittent HTML document to PDF."#,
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
fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Html(options) => handle_html_conversion(&options, &cli.options),
        Commands::Pdf(options) => handle_pdf_conversion(&options, &cli.options),
    }
}
