//! `gtin` — command-line tool for the [`gtin`] crate.

mod batch;
mod cli;
mod commands;
mod output;

use clap::Parser;
use cli::Cli;

/// Process exit codes.
pub mod exit {
    /// Success / valid.
    pub const OK: i32 = 0;
    /// Invalid GTIN, or an operation that was not possible.
    pub const INVALID: i32 = 1;
    /// Error: empty input, non-digit input, or no digits found.
    pub const ERROR: i32 = 2;
}

fn main() {
    let cli = Cli::parse();
    std::process::exit(commands::run(cli));
}
