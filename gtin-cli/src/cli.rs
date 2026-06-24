//! clap argument definitions.

use clap::{Args, Parser, Subcommand};

/// Pipe-friendly command-line tool for validating, transforming, and
/// generating GTINs.
///
/// Most commands take a single GTIN, or `-` to read one GTIN per line from
/// stdin (batch mode).
#[derive(Parser, Debug)]
#[command(name = "gtin", version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    #[command(flatten)]
    pub opts: GlobalOpts,
}

/// Output / formatting flags, available on every subcommand.
#[derive(Args, Debug, Clone, Default)]
pub struct GlobalOpts {
    /// Output as JSON (analyze and batch modes).
    #[arg(long, global = true)]
    pub json: bool,

    /// Output as TSV (batch mode only).
    #[arg(long, global = true)]
    pub tsv: bool,

    /// Suppress labels; print only the value.
    #[arg(long, short, global = true)]
    pub quiet: bool,

    /// Force color output.
    #[arg(long, global = true)]
    pub color: bool,

    /// Disable color output.
    #[arg(long, global = true)]
    pub no_color: bool,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Validate the check digit. Exit 0 = valid, 1 = invalid, 2 = error.
    Validate { input: String },
    /// Strip non-digit characters.
    Clean { input: String },
    /// Return the 14-digit dedup key (last digit '0').
    Normalize { input: String },
    /// Return a valid GTIN-14 with the correct check digit.
    Fix { input: String },
    /// Strip padding to the shortest standard form.
    Strip { input: String },
    /// Reformat to 14 digits.
    To14 { input: String },
    /// Reformat to 13 digits (EAN-13). Fails if not possible.
    To13 { input: String },
    /// Reformat to 12 digits (UPC-A). Fails if not possible.
    To12 { input: String },
    /// Reformat to 8 digits (EAN-8). Fails if not possible.
    To8 { input: String },
    /// Full analysis — all fields.
    Analyze { input: String },
    /// Generate N random valid GTIN-14s to stdout (default 1,000,000).
    Generate {
        /// How many to generate.
        count: Option<usize>,
        /// Produce GTINs with intentionally wrong check digits.
        #[arg(long)]
        invalid: bool,
    },
}
