//! Output formatting: color handling and the various human/JSON/TSV renderers.

use crate::cli::GlobalOpts;
use gtin::GtinInfo;
use std::io::IsTerminal;

/// Whether to emit ANSI color, resolving the flag precedence and tty check.
#[must_use]
pub fn use_color(opts: &GlobalOpts) -> bool {
    if opts.no_color {
        false
    } else if opts.color {
        true
    } else {
        std::io::stdout().is_terminal()
    }
}

/// Wrap `s` in an ANSI color if `enabled`.
fn paint(s: &str, code: &str, enabled: bool) -> String {
    if enabled {
        format!("\x1b[{code}m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

/// Human-readable single-line result for `validate`.
#[must_use]
pub fn validate_human(valid: bool, expected: char, actual: char, color: bool) -> String {
    if valid {
        paint("✓ valid", "32", color)
    } else {
        let msg = format!("✗ invalid — expected check digit: {expected}, got: {actual}");
        paint(&msg, "31", color)
    }
}

/// The multi-line labeled `analyze` block.
#[must_use]
pub fn analyze_human(info: &GtinInfo, color: bool) -> String {
    let valid = if info.is_valid {
        paint("yes", "32", color)
    } else {
        paint("no", "31", color)
    };
    format!(
        "raw:                 {}\n\
         cleaned:             {}\n\
         gtin14:              {}\n\
         canonical:           {}\n\
         format:              {}\n\
         valid:               {}\n\
         check digit:         {}\n\
         expected:            {}",
        info.raw,
        info.digits,
        info.gtin14,
        info.canonical,
        info.format,
        valid,
        info.check_digit,
        info.expected_check_digit,
    )
}

/// JSON object for `analyze` (single `--json` and NDJSON batch lines).
#[must_use]
pub fn analyze_json(info: &GtinInfo) -> serde_json::Value {
    serde_json::json!({
        "raw": info.raw,
        "cleaned": info.digits,
        "gtin14": info.gtin14,
        "canonical": info.canonical,
        "format": info.format.to_string(),
        "valid": info.is_valid,
        "check_digit": info.check_digit.to_string(),
        "expected_check_digit": info.expected_check_digit.to_string(),
    })
}
