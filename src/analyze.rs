//! The one-call rich analysis entry point.

use crate::check::{compute_check_digit, validate};
use crate::clean::clean;
use crate::format::{detect_format, strip_padding, to_gtin14};
use crate::types::{GtinError, GtinInfo};

/// Analyze a GTIN, computing every derived field in a single call.
///
/// Returns [`GtinError::Empty`] if the input has no digits, or
/// [`GtinError::TooLong`] if it has more than 14 significant digits.
///
/// ```
/// use gtin::{analyze, GtinFormat};
/// let info = analyze("7350053850019").unwrap();
/// assert_eq!(info.raw, "7350053850019");
/// assert_eq!(info.digits, "7350053850019");
/// assert_eq!(info.gtin14, "07350053850019");
/// assert_eq!(info.canonical, "7350053850019");
/// assert_eq!(info.format, GtinFormat::Ean13);
/// assert!(info.is_valid);
/// assert!(!info.is_weight_based);
/// assert_eq!(info.check_digit, '9');
/// assert_eq!(info.expected_check_digit, '9');
///
/// let bad = analyze("7350053850018").unwrap();
/// assert!(!bad.is_valid);
/// assert!(bad.is_weight_based);
/// assert_eq!(bad.check_digit, '8');
/// assert_eq!(bad.expected_check_digit, '9');
/// ```
pub fn analyze(input: &str) -> Result<GtinInfo, GtinError> {
    let digits = clean(input);
    if digits.is_empty() {
        return Err(GtinError::Empty);
    }
    if digits.trim_start_matches('0').len() > 14 {
        return Err(GtinError::TooLong);
    }

    // Both unwraps below are infallible: we have already established that the
    // input has 1..=14 significant digits, so padding and stripping succeed.
    let gtin14 = to_gtin14(input).unwrap_or_default();
    let canonical = strip_padding(input).unwrap_or_default();

    let check_digit = gtin14.chars().next_back().unwrap_or('0');
    let expected_check_digit = compute_check_digit(&gtin14[..13]).unwrap_or('0');
    let is_valid = validate(input);

    Ok(GtinInfo {
        raw: input.to_string(),
        digits,
        gtin14,
        canonical,
        format: detect_format(input),
        is_valid,
        is_weight_based: !is_valid,
        check_digit,
        expected_check_digit,
    })
}
