//! Runs the compiled binary and verifies the files it creates.
//!
//! The tests which create PDF documents require Chromium. A portable build is downloaded
//! if no supported browser is installed.

mod common;
mod html_to_pdf;
mod markdown_to_html;
mod markdown_to_pdf;
mod output;
