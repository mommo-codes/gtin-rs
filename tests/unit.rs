//! Unit tests — ports the C library's suite and extends it to cover the new
//! Rust API (formats, conversions, and `analyze`).

use gtin::*;

// ---------------------------------------------------------------------------
// clean()
// ---------------------------------------------------------------------------

#[test]
fn clean_strips_separators() {
    assert_eq!(clean("7-350 053.850.019"), "7350053850019");
}

#[test]
fn clean_strips_label_prefix() {
    assert_eq!(clean("EAN: 7350053850019"), "7350053850019");
}

#[test]
fn clean_empty_input() {
    assert_eq!(clean(""), "");
}

#[test]
fn clean_pure_non_digits() {
    assert_eq!(clean("abc"), "");
}

#[test]
fn clean_preserves_leading_zeros() {
    assert_eq!(clean("00045716239"), "00045716239");
}

#[test]
fn clean_handles_unicode() {
    // Non-ASCII characters (including non-ASCII digit-like chars) are skipped.
    assert_eq!(clean("７３５0053850019"), "0053850019");
    assert_eq!(clean("🦓123🦓456"), "123456");
}

// ---------------------------------------------------------------------------
// compute_check_digit()
// ---------------------------------------------------------------------------

#[test]
fn check_digit_known_value() {
    assert_eq!(compute_check_digit("0735005385001"), Some('9'));
}

#[test]
fn check_digit_all_zeros() {
    assert_eq!(compute_check_digit("0000000000000"), Some('0'));
}

#[test]
fn check_digit_all_nines() {
    assert_eq!(compute_check_digit("9999999999999"), Some('7'));
}

#[test]
fn check_digit_single_one() {
    assert_eq!(compute_check_digit("0000000000001"), Some('7'));
}

#[test]
fn check_digit_empty_is_none() {
    assert_eq!(compute_check_digit(""), None);
}

#[test]
fn check_digit_rejects_non_digits() {
    assert_eq!(compute_check_digit("01234567890ab"), None);
}

#[test]
fn check_digit_short_base() {
    // UPC-A base (11 digits) — leading zeros don't change the result.
    assert_eq!(compute_check_digit("01234567890"), compute_check_digit("0001234567890"));
}

// ---------------------------------------------------------------------------
// validate()
// ---------------------------------------------------------------------------

#[test]
fn validate_ean13() {
    assert!(validate("7350053850019"));
}

#[test]
fn validate_ean13_with_leading_zero() {
    assert!(validate("07350053850019"));
}

#[test]
fn validate_upca() {
    assert!(validate("012345678905"));
}

#[test]
fn validate_ean8() {
    assert!(validate("12345670"));
}

#[test]
fn validate_all_zeros() {
    assert!(validate("00000000000000"));
}

#[test]
fn validate_wrong_check_digit() {
    assert!(!validate("7350053850018"));
}

#[test]
fn validate_empty() {
    assert!(!validate(""));
}

#[test]
fn validate_non_digits() {
    assert!(!validate("abc"));
}

#[test]
fn validate_messy_but_valid() {
    assert!(validate("7-350-053-850-019"));
}

// ---------------------------------------------------------------------------
// is_weight_based()
// ---------------------------------------------------------------------------

#[test]
fn weight_based_false_for_valid() {
    assert!(!is_weight_based("7350053850019"));
}

#[test]
fn weight_based_true_for_invalid() {
    assert!(is_weight_based("7350053850018"));
}

#[test]
fn weight_based_is_complement_of_validate() {
    for s in [
        "7350053850019",
        "7350053850018",
        "012345678905",
        "12345670",
        "",
        "abc",
        "00000000000000",
        "99999999999999",
    ] {
        assert_eq!(is_weight_based(s), !validate(s), "mismatch for {s:?}");
    }
}

// ---------------------------------------------------------------------------
// with_check_digit()
// ---------------------------------------------------------------------------

#[test]
fn with_check_digit_valid_input() {
    assert_eq!(with_check_digit("7350053850019"), Some("07350053850019".to_string()));
}

#[test]
fn with_check_digit_corrects_wrong() {
    assert_eq!(with_check_digit("7350053850018"), Some("07350053850019".to_string()));
}

#[test]
fn with_check_digit_upca() {
    assert_eq!(with_check_digit("012345678905"), Some("00012345678905".to_string()));
}

#[test]
fn with_check_digit_ean8() {
    assert_eq!(with_check_digit("12345670"), Some("00000012345670".to_string()));
}

#[test]
fn with_check_digit_messy() {
    assert_eq!(with_check_digit("7-350-053-850-019"), Some("07350053850019".to_string()));
}

#[test]
fn with_check_digit_all_zeros() {
    assert_eq!(with_check_digit("0000000000000"), Some("00000000000000".to_string()));
}

#[test]
fn with_check_digit_empty() {
    assert_eq!(with_check_digit(""), None);
}

#[test]
fn with_check_digit_output_always_valid() {
    assert!(validate(&with_check_digit("7350053850018").unwrap()));
}

// ---------------------------------------------------------------------------
// normalize()
// ---------------------------------------------------------------------------

#[test]
fn normalize_basic() {
    assert_eq!(normalize("7350053850019"), Some("07350053850010".to_string()));
}

#[test]
fn normalize_leading_zero_same_key() {
    assert_eq!(normalize("07350053850019"), Some("07350053850010".to_string()));
}

#[test]
fn normalize_empty() {
    assert_eq!(normalize(""), None);
}

#[test]
fn normalize_dedups_valid_and_weight_based() {
    // A valid GTIN and its weight-based twin share the same normalized key.
    assert_eq!(normalize("7350053850019"), normalize("7350053850018"));
}

// ---------------------------------------------------------------------------
// detect_format()
// ---------------------------------------------------------------------------

#[test]
fn detect_ean8_from_8() {
    assert_eq!(detect_format("12345670"), GtinFormat::Ean8);
}

#[test]
fn detect_ean8_from_padded_14() {
    assert_eq!(detect_format("00000012345670"), GtinFormat::Ean8);
}

#[test]
fn detect_upca() {
    assert_eq!(detect_format("00012345678905"), GtinFormat::UpcA);
}

#[test]
fn detect_ean13() {
    assert_eq!(detect_format("7350053850019"), GtinFormat::Ean13);
    assert_eq!(detect_format("07350053850019"), GtinFormat::Ean13);
}

#[test]
fn detect_gtin14_cannot_strip() {
    assert_eq!(detect_format("99999999999990"), GtinFormat::Gtin14);
}

#[test]
fn detect_unknown_for_empty() {
    assert_eq!(detect_format(""), GtinFormat::Unknown);
}

#[test]
fn detect_unknown_for_too_long() {
    assert_eq!(detect_format("123456789012345"), GtinFormat::Unknown);
}

// ---------------------------------------------------------------------------
// to_gtin14()
// ---------------------------------------------------------------------------

#[test]
fn to_gtin14_pads() {
    assert_eq!(to_gtin14("7350053850019"), Some("07350053850019".to_string()));
    assert_eq!(to_gtin14("12345670"), Some("00000012345670".to_string()));
}

#[test]
fn to_gtin14_already_14() {
    assert_eq!(to_gtin14("99999999999999"), Some("99999999999999".to_string()));
}

#[test]
fn to_gtin14_empty() {
    assert_eq!(to_gtin14(""), None);
}

#[test]
fn to_gtin14_too_long() {
    assert_eq!(to_gtin14("123456789012345"), None);
}

#[test]
fn to_gtin14_extra_leading_zeros_ok() {
    // 18 chars but only 8 significant digits.
    assert_eq!(to_gtin14("0000000000012345670"), Some("00000012345670".to_string()));
}

// ---------------------------------------------------------------------------
// to_gtin13 / 12 / 8 — success and failure cases
// ---------------------------------------------------------------------------

#[test]
fn to_gtin13_success() {
    assert_eq!(to_gtin13("07350053850019"), Some("7350053850019".to_string()));
    assert_eq!(to_gtin13("12345670"), Some("0000012345670".to_string()));
}

#[test]
fn to_gtin13_failure() {
    assert_eq!(to_gtin13("99999999999990"), None);
    assert_eq!(to_gtin13(""), None);
}

#[test]
fn to_gtin12_success() {
    assert_eq!(to_gtin12("00012345678905"), Some("012345678905".to_string()));
}

#[test]
fn to_gtin12_failure() {
    assert_eq!(to_gtin12("07350053850019"), None);
    assert_eq!(to_gtin12(""), None);
}

#[test]
fn to_gtin8_success() {
    assert_eq!(to_gtin8("00000012345670"), Some("12345670".to_string()));
}

#[test]
fn to_gtin8_failure() {
    assert_eq!(to_gtin8("07350053850019"), None);
    assert_eq!(to_gtin8(""), None);
}

#[test]
fn to_gtin_chaining_preserves_gtin14() {
    // to_gtin14(to_gtin8(x)?) == to_gtin14(x)
    let x = "00000012345670";
    let via8 = to_gtin8(x).unwrap();
    assert_eq!(to_gtin14(&via8), to_gtin14(x));

    let y = "00012345678905";
    let via12 = to_gtin12(y).unwrap();
    assert_eq!(to_gtin14(&via12), to_gtin14(y));

    let z = "07350053850019";
    let via13 = to_gtin13(z).unwrap();
    assert_eq!(to_gtin14(&via13), to_gtin14(z));
}

// ---------------------------------------------------------------------------
// strip_padding()
// ---------------------------------------------------------------------------

#[test]
fn strip_padding_ean8() {
    assert_eq!(strip_padding("00000012345670"), Some("12345670".to_string()));
}

#[test]
fn strip_padding_upca() {
    assert_eq!(strip_padding("00012345678905"), Some("012345678905".to_string()));
}

#[test]
fn strip_padding_ean13() {
    assert_eq!(strip_padding("07350053850019"), Some("7350053850019".to_string()));
}

#[test]
fn strip_padding_gtin14_cannot_strip() {
    assert_eq!(strip_padding("99999999999997"), Some("99999999999997".to_string()));
}

#[test]
fn strip_padding_short_input_to_ean8() {
    assert_eq!(strip_padding("00045716239"), Some("45716239".to_string()));
}

#[test]
fn strip_padding_empty() {
    assert_eq!(strip_padding(""), None);
}

// ---------------------------------------------------------------------------
// analyze()
// ---------------------------------------------------------------------------

#[test]
fn analyze_valid_ean13_all_fields() {
    let info = analyze("7350053850019").unwrap();
    assert_eq!(info.raw, "7350053850019");
    assert_eq!(info.digits, "7350053850019");
    assert_eq!(info.gtin14, "07350053850019");
    assert_eq!(info.canonical, "7350053850019");
    assert_eq!(info.format, GtinFormat::Ean13);
    assert!(info.is_valid);
    assert!(!info.is_weight_based);
    assert_eq!(info.check_digit, '9');
    assert_eq!(info.expected_check_digit, '9');
}

#[test]
fn analyze_invalid_check_digit() {
    let info = analyze("7350053850018").unwrap();
    assert!(!info.is_valid);
    assert!(info.is_weight_based);
    assert_eq!(info.check_digit, '8');
    assert_eq!(info.expected_check_digit, '9');
}

#[test]
fn analyze_messy_input_preserves_raw() {
    let info = analyze("EAN: 7-350-053-850-019").unwrap();
    assert_eq!(info.raw, "EAN: 7-350-053-850-019");
    assert_eq!(info.digits, "7350053850019");
    assert_eq!(info.gtin14, "07350053850019");
    assert!(info.is_valid);
}

#[test]
fn analyze_upca_canonical() {
    let info = analyze("00012345678905").unwrap();
    assert_eq!(info.canonical, "012345678905");
    assert_eq!(info.format, GtinFormat::UpcA);
}

#[test]
fn analyze_error_empty() {
    assert_eq!(analyze(""), Err(GtinError::Empty));
    assert_eq!(analyze("abc"), Err(GtinError::Empty));
}

#[test]
fn analyze_error_too_long() {
    assert_eq!(analyze("123456789012345"), Err(GtinError::TooLong));
}

// ---------------------------------------------------------------------------
// Display impls
// ---------------------------------------------------------------------------

#[test]
fn display_format() {
    assert_eq!(GtinFormat::Ean8.to_string(), "EAN-8");
    assert_eq!(GtinFormat::UpcA.to_string(), "UPC-A");
    assert_eq!(GtinFormat::Ean13.to_string(), "EAN-13");
    assert_eq!(GtinFormat::Gtin14.to_string(), "GTIN-14");
    assert_eq!(GtinFormat::Unknown.to_string(), "Unknown");
}

#[test]
fn display_error() {
    assert_eq!(GtinError::Empty.to_string(), "input contained no digits");
    assert!(GtinError::TooLong.to_string().contains("more than 14"));
    assert!(GtinError::InvalidLength(9).to_string().contains('9'));
}

#[test]
fn display_info() {
    let info = analyze("7350053850019").unwrap();
    assert!(info.to_string().contains("EAN-13"));
    assert!(info.to_string().contains("valid"));
}

// ---------------------------------------------------------------------------
// No-panic robustness
// ---------------------------------------------------------------------------

#[test]
fn never_panics_on_weird_input() {
    let inputs = ["", "abc", "🦓", "\0\0", &"9".repeat(10_000), "  -- ", "0", "٠١٢٣"];
    for s in inputs {
        let _ = clean(s);
        let _ = validate(s);
        let _ = is_weight_based(s);
        let _ = compute_check_digit(s);
        let _ = with_check_digit(s);
        let _ = normalize(s);
        let _ = detect_format(s);
        let _ = to_gtin14(s);
        let _ = to_gtin13(s);
        let _ = to_gtin12(s);
        let _ = to_gtin8(s);
        let _ = strip_padding(s);
        let _ = analyze(s);
    }
}
