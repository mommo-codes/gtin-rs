//! One handler per subcommand, dispatching to single or batch mode.

use crate::batch;
use crate::cli::{Cli, Command, GlobalOpts};
use crate::exit;
use crate::output;
use gtin::{
    analyze, clean, normalize, strip_padding, to_gtin12, to_gtin13, to_gtin14, to_gtin8,
    with_check_digit,
};
use std::io::{self, BufWriter, Write};

/// Marker for stdin batch input.
const STDIN: &str = "-";

/// Run the parsed CLI, returning the process exit code.
pub fn run(cli: Cli) -> i32 {
    let opts = &cli.opts;
    match &cli.command {
        Command::Validate { input } => validate(input, opts),
        Command::Clean { input } => transform(input, opts, |s| Some(clean(s))),
        Command::Normalize { input } => transform(input, opts, normalize),
        Command::Fix { input } => transform(input, opts, with_check_digit),
        Command::Strip { input } => transform(input, opts, strip_padding),
        Command::To14 { input } => transform(input, opts, to_gtin14),
        Command::To13 { input } => transform(input, opts, to_gtin13),
        Command::To12 { input } => transform(input, opts, to_gtin12),
        Command::To8 { input } => transform(input, opts, to_gtin8),
        Command::Analyze { input } => analyze_cmd(input, opts),
        Command::Generate { count, invalid } => generate(*count, *invalid, opts),
    }
}

fn validate(input: &str, opts: &GlobalOpts) -> i32 {
    if input == STDIN {
        return batch::validate(opts);
    }
    match analyze(input) {
        Ok(info) => {
            if opts.quiet {
                println!("{}", if info.is_valid { "valid" } else { "invalid" });
            } else {
                println!(
                    "{}",
                    output::validate_human(
                        info.is_valid,
                        info.expected_check_digit,
                        info.check_digit,
                        output::use_color(opts),
                    )
                );
            }
            if info.is_valid {
                exit::OK
            } else {
                exit::INVALID
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            exit::ERROR
        }
    }
}

fn transform<F>(input: &str, opts: &GlobalOpts, op: F) -> i32
where
    F: Fn(&str) -> Option<String>,
{
    if input == STDIN {
        return batch::transform(opts, op);
    }
    if clean(input).is_empty() {
        eprintln!("error: no digits in input");
        return exit::ERROR;
    }
    match op(input) {
        Some(value) => {
            println!("{value}");
            exit::OK
        }
        None => {
            eprintln!("error: cannot represent input in the requested format");
            exit::INVALID
        }
    }
}

fn analyze_cmd(input: &str, opts: &GlobalOpts) -> i32 {
    if input == STDIN {
        return batch::analyze_lines(opts);
    }
    match analyze(input) {
        Ok(info) => {
            if opts.json {
                println!("{}", output::analyze_json(&info));
            } else {
                println!("{}", output::analyze_human(&info, output::use_color(opts)));
            }
            exit::OK
        }
        Err(e) => {
            eprintln!("error: {e}");
            exit::ERROR
        }
    }
}

/// `generate` — random valid (or `--invalid`) GTIN-14s to stdout.
fn generate(count: Option<usize>, invalid: bool, opts: &GlobalOpts) -> i32 {
    let n = count.unwrap_or(1_000_000);
    let mut rng = rand::thread_rng();
    let out = io::stdout();
    let mut w = BufWriter::new(out.lock());

    if opts.json {
        let _ = write!(w, "[");
        for i in 0..n {
            if i > 0 {
                let _ = write!(w, ",");
            }
            let _ = write!(w, "\"{}\"", random_gtin(&mut rng, invalid));
        }
        let _ = writeln!(w, "]");
    } else {
        for _ in 0..n {
            let _ = writeln!(w, "{}", random_gtin(&mut rng, invalid));
        }
    }
    let _ = w.flush();
    exit::OK
}

/// Build one random GTIN-14. With `invalid`, the check digit is bumped by
/// +1 mod 10 so the result fails validation.
fn random_gtin<R: rand::Rng>(rng: &mut R, invalid: bool) -> String {
    let mut base = String::with_capacity(13);
    for _ in 0..13 {
        base.push(char::from(b'0' + rng.gen_range(0u8..10)));
    }
    // `base` is always 13 ASCII digits, so this is always `Some`.
    let gtin = with_check_digit(&base).unwrap_or_else(|| "0".repeat(14));
    if !invalid {
        return gtin;
    }
    let mut bytes = gtin.into_bytes();
    if let Some(last) = bytes.last_mut() {
        *last = b'0' + (*last - b'0' + 1) % 10;
    }
    // Bytes are all ASCII digits, so this never fails.
    String::from_utf8(bytes).unwrap_or_else(|_| "0".repeat(14))
}
