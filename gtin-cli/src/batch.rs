//! Stdin batch processing — the high-throughput path (1M+ lines).
//!
//! Each function reads one GTIN per line from stdin and writes one result per
//! line to stdout, using a buffered reader/writer so throughput stays high.

use crate::cli::GlobalOpts;
use crate::exit;
use crate::output;
use gtin::{analyze, GtinError};
use std::io::{self, BufRead, BufWriter, Write};

/// Output mode derived from the flags (TSV takes precedence over JSON only if
/// both are set; in practice callers pass at most one).
fn lines<R: BufRead>(reader: R) -> impl Iterator<Item = String> {
    reader.lines().map_while(Result::ok)
}

/// `validate` over stdin. Exit 2 if any line errored, else 1 if any invalid,
/// else 0.
pub fn validate(opts: &GlobalOpts) -> i32 {
    let stdin = io::stdin();
    let out = io::stdout();
    let mut w = BufWriter::new(out.lock());

    let mut code = exit::OK;
    for line in lines(stdin.lock()) {
        let gtin = line.trim();
        match analyze(gtin) {
            Ok(info) => {
                let valid = info.is_valid;
                if !valid {
                    code = code.max(exit::INVALID);
                }
                if opts.json {
                    let v = if valid {
                        serde_json::json!({ "gtin": gtin, "valid": true })
                    } else {
                        serde_json::json!({
                            "gtin": gtin,
                            "valid": false,
                            "expected_check_digit": info.expected_check_digit.to_string(),
                            "actual_check_digit": info.check_digit.to_string(),
                        })
                    };
                    let _ = writeln!(w, "{v}");
                } else if opts.tsv {
                    let label = if valid { "valid" } else { "invalid" };
                    let _ = writeln!(w, "{gtin}\t{label}\t{valid}");
                } else if valid {
                    let _ = writeln!(w, "{gtin}\tvalid");
                } else {
                    let _ = writeln!(
                        w,
                        "{gtin}\tinvalid (expected: {}, got: {})",
                        info.expected_check_digit, info.check_digit
                    );
                }
            }
            Err(e) => {
                code = code.max(exit::ERROR);
                emit_error(&mut w, opts, gtin, &e);
            }
        }
    }
    let _ = w.flush();
    code
}

/// A transform command (`clean`, `normalize`, `fix`, `strip`, `to*`) over
/// stdin. `op` maps a line to its result; `None` means "not possible".
pub fn transform<F>(opts: &GlobalOpts, op: F) -> i32
where
    F: Fn(&str) -> Option<String>,
{
    let stdin = io::stdin();
    let out = io::stdout();
    let mut w = BufWriter::new(out.lock());

    for line in lines(stdin.lock()) {
        let gtin = line.trim();
        let result = op(gtin);
        if opts.json {
            let v = serde_json::json!({ "input": gtin, "result": result });
            let _ = writeln!(w, "{v}");
        } else if opts.tsv {
            let _ = writeln!(w, "{gtin}\t{}", result.as_deref().unwrap_or(""));
        } else {
            let _ = writeln!(w, "{}", result.as_deref().unwrap_or(""));
        }
    }
    let _ = w.flush();
    exit::OK
}

/// `analyze` over stdin.
pub fn analyze_lines(opts: &GlobalOpts) -> i32 {
    let stdin = io::stdin();
    let out = io::stdout();
    let mut w = BufWriter::new(out.lock());

    for line in lines(stdin.lock()) {
        let gtin = line.trim();
        match analyze(gtin) {
            Ok(info) => {
                if opts.json {
                    let _ = writeln!(w, "{}", output::analyze_json(&info));
                } else if opts.tsv {
                    let _ = writeln!(
                        w,
                        "{}\t{}\t{}",
                        info.gtin14, info.format, info.is_valid
                    );
                } else {
                    let valid = if info.is_valid { "valid" } else { "invalid" };
                    let _ = writeln!(w, "{}\t{}\t{}", info.gtin14, info.format, valid);
                }
            }
            Err(e) => emit_error(&mut w, opts, gtin, &e),
        }
    }
    let _ = w.flush();
    exit::OK
}

/// Write a per-line error in the active format.
fn emit_error<W: Write>(w: &mut W, opts: &GlobalOpts, gtin: &str, e: &GtinError) {
    if opts.json {
        let v = serde_json::json!({ "gtin": gtin, "error": e.to_string() });
        let _ = writeln!(w, "{v}");
    } else if opts.tsv {
        let _ = writeln!(w, "{gtin}\terror\t{e}");
    } else {
        let _ = writeln!(w, "{gtin}\terror ({e})");
    }
}
