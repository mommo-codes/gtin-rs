//! Integration tests — invoke the compiled `gtin` binary and assert on its
//! stdout and exit code.

use std::io::Write;
use std::process::{Command, Stdio};

/// Path to the built binary (provided by Cargo for the `gtin` bin target).
const BIN: &str = env!("CARGO_BIN_EXE_gtin");

/// Run the binary with `args`, optionally feeding `stdin`. Returns
/// `(stdout, exit_code)`.
fn run(args: &[&str], stdin: Option<&str>) -> (String, i32) {
    let mut cmd = Command::new(BIN);
    cmd.args(args).stdout(Stdio::piped()).stderr(Stdio::null());
    if stdin.is_some() {
        cmd.stdin(Stdio::piped());
    }
    let mut child = cmd.spawn().expect("spawn gtin");
    if let Some(input) = stdin {
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(input.as_bytes())
            .expect("write stdin");
    }
    let out = child.wait_with_output().expect("wait");
    let code = out.status.code().expect("exit code");
    (String::from_utf8(out.stdout).expect("utf8"), code)
}

// ── single-GTIN commands ───────────────────────────────────────────────

#[test]
fn validate_valid_exit_0() {
    let (out, code) = run(&["validate", "7350053850019", "--no-color"], None);
    assert_eq!(code, 0);
    assert!(out.contains("valid"));
}

#[test]
fn validate_invalid_exit_1() {
    let (out, code) = run(&["validate", "7350053850018", "--no-color"], None);
    assert_eq!(code, 1);
    assert!(out.contains("invalid"));
    assert!(out.contains('9')); // expected check digit
}

#[test]
fn validate_quiet() {
    let (out, code) = run(&["validate", "7350053850018", "-q"], None);
    assert_eq!(code, 1);
    assert_eq!(out.trim(), "invalid");
}

#[test]
fn validate_no_digits_exit_2() {
    let (_out, code) = run(&["validate", "abc"], None);
    assert_eq!(code, 2);
}

#[test]
fn clean_strips_separators() {
    let (out, code) = run(&["clean", "7-350 053.850.019"], None);
    assert_eq!(code, 0);
    assert_eq!(out.trim(), "7350053850019");
}

#[test]
fn normalize_outputs_key() {
    let (out, code) = run(&["normalize", "7350053850019"], None);
    assert_eq!(code, 0);
    assert_eq!(out.trim(), "07350053850010");
}

#[test]
fn fix_corrects_check_digit() {
    let (out, code) = run(&["fix", "7-350 053.850.019"], None);
    assert_eq!(code, 0);
    assert_eq!(out.trim(), "07350053850019");
}

#[test]
fn strip_to_ean8() {
    let (out, code) = run(&["strip", "00000012345670"], None);
    assert_eq!(code, 0);
    assert_eq!(out.trim(), "12345670");
}

#[test]
fn to14_pads() {
    let (out, code) = run(&["to14", "12345670"], None);
    assert_eq!(code, 0);
    assert_eq!(out.trim(), "00000012345670");
}

#[test]
fn to13_success() {
    let (out, code) = run(&["to13", "07350053850019"], None);
    assert_eq!(code, 0);
    assert_eq!(out.trim(), "7350053850019");
}

#[test]
fn to8_failure_exit_1() {
    let (_out, code) = run(&["to8", "07350053850019"], None);
    assert_eq!(code, 1);
}

#[test]
fn transform_no_digits_exit_2() {
    let (_out, code) = run(&["fix", "abc"], None);
    assert_eq!(code, 2);
}

// ── analyze ────────────────────────────────────────────────────────────

#[test]
fn analyze_human_has_fields() {
    let (out, code) = run(&["analyze", "7350053850019", "--no-color"], None);
    assert_eq!(code, 0);
    assert!(out.contains("gtin14:"));
    assert!(out.contains("EAN-13"));
    assert!(out.contains("07350053850019"));
}

#[test]
fn analyze_json_is_valid_json() {
    let (out, code) = run(&["analyze", "7350053850019", "--json"], None);
    assert_eq!(code, 0);
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("valid JSON");
    assert_eq!(v["gtin14"], "07350053850019");
    assert_eq!(v["valid"], true);
    assert_eq!(v["format"], "EAN-13");
}

#[test]
fn analyze_too_long_exit_2() {
    let (_out, code) = run(&["analyze", "123456789012345"], None);
    assert_eq!(code, 2);
}

// ── batch (stdin) ──────────────────────────────────────────────────────

#[test]
fn batch_validate_plain() {
    let input = "7350053850019\n7350053850018\n";
    let (out, _code) = run(&["validate", "-"], Some(input));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("valid"));
    assert!(lines[1].contains("invalid"));
}

#[test]
fn batch_validate_100_lines() {
    // 100 valid GTINs (generated) should all validate, output 100 lines.
    let (gen, _) = run(&["generate", "100"], None);
    let count = gen.lines().count();
    assert_eq!(count, 100);
    let (out, code) = run(&["validate", "-"], Some(&gen));
    assert_eq!(out.lines().count(), 100);
    assert_eq!(code, 0); // all valid
    assert_eq!(out.matches("invalid").count(), 0);
}

#[test]
fn batch_validate_tsv_is_tab_separated() {
    let input = "7350053850019\n";
    let (out, _code) = run(&["validate", "-", "--tsv"], Some(input));
    let line = out.lines().next().expect("one line");
    let fields: Vec<&str> = line.split('\t').collect();
    assert_eq!(fields, vec!["7350053850019", "valid", "true"]);
}

#[test]
fn batch_validate_json_is_ndjson() {
    let input = "7350053850019\n7350053850018\n";
    let (out, _code) = run(&["validate", "-", "--json"], Some(input));
    for line in out.lines() {
        let _: serde_json::Value = serde_json::from_str(line).expect("each line is JSON");
    }
}

#[test]
fn batch_fix() {
    let input = "7350053850018\n12345670\n";
    let (out, _code) = run(&["fix", "-"], Some(input));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines, vec!["07350053850019", "00000012345670"]);
}

// ── generate ───────────────────────────────────────────────────────────

#[test]
fn generate_line_count_and_all_valid() {
    let (out, code) = run(&["generate", "500"], None);
    assert_eq!(code, 0);
    assert_eq!(out.lines().count(), 500);
    for line in out.lines() {
        assert_eq!(line.len(), 14, "each GTIN is 14 digits: {line}");
        assert!(line.bytes().all(|b| b.is_ascii_digit()));
    }
    // Re-validate the whole batch through the binary.
    let (vout, vcode) = run(&["validate", "-"], Some(&out));
    assert_eq!(vcode, 0);
    assert_eq!(vout.matches("invalid").count(), 0);
}

#[test]
fn generate_invalid_all_fail() {
    let (out, _code) = run(&["generate", "200", "--invalid"], None);
    assert_eq!(out.lines().count(), 200);
    let (vout, vcode) = run(&["validate", "-"], Some(&out));
    assert_eq!(vcode, 1); // at least one invalid
    assert_eq!(vout.lines().filter(|l| l.contains("invalid")).count(), 200);
}

#[test]
fn generate_json_is_array() {
    let (out, code) = run(&["generate", "5", "--json"], None);
    assert_eq!(code, 0);
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("valid JSON array");
    assert_eq!(v.as_array().expect("array").len(), 5);
}
