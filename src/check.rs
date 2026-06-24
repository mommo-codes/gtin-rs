//! GS1 Mod-10 check digit computation, validation, and the Swedish
//! weight-based item rule.

use crate::clean::{clean, pad_left};

/// Compute the GS1 Mod-10 check digit for a digit string of up to 13 digits.
///
/// The input should be the first 13 digits of a GTIN-14; leading zeros are
/// fine and do not affect the result. Returns `None` if `base` is empty or
/// contains any non-digit character.
///
/// The algorithm iterates right-to-left, weighting the rightmost digit by 3
/// and alternating 3, 1, 3, 1…; the check digit is `(10 - (sum % 10)) % 10`.
///
/// ```
/// use gtin::compute_check_digit;
/// assert_eq!(compute_check_digit("0735005385001"), Some('9'));
/// assert_eq!(compute_check_digit("0000000000000"), Some('0'));
/// assert_eq!(compute_check_digit("9999999999999"), Some('7'));
/// assert_eq!(compute_check_digit("0000000000001"), Some('7'));
/// assert_eq!(compute_check_digit(""), None);
/// ```
#[must_use]
pub fn compute_check_digit(base: &str) -> Option<char> {
    if base.is_empty() {
        return None;
    }

    let mut sum: u32 = 0;
    // Iterate right-to-left: rightmost digit gets weight 3, then alternate.
    for (i, b) in base.bytes().rev().enumerate() {
        if !b.is_ascii_digit() {
            return None;
        }
        let digit = u32::from(b - b'0');
        let weight = if i % 2 == 0 { 3 } else { 1 };
        sum += digit * weight;
    }

    let check = (10 - (sum % 10)) % 10;
    // `check` is always 0–9, so this cast and conversion cannot fail.
    char::from_digit(check, 10)
}

/// Return `true` if `input` carries a valid GS1 check digit.
///
/// The input is cleaned (non-digits stripped) and padded to 14 digits before
/// checking. Empty input (no digits) returns `false`. Never panics.
///
/// ```
/// use gtin::validate;
/// assert!(validate("7350053850019"));
/// assert!(validate("07350053850019")); // same GTIN, leading zero
/// assert!(validate("012345678905"));   // valid UPC-A
/// assert!(validate("12345670"));       // valid EAN-8
/// assert!(validate("00000000000000")); // all zeros
/// assert!(!validate("7350053850018")); // wrong check digit
/// assert!(!validate(""));
/// assert!(!validate("abc"));
/// ```
#[must_use]
pub fn validate(input: &str) -> bool {
    let digits = clean(input);
    if digits.is_empty() {
        return false;
    }
    let gtin14 = pad_left(&digits, 14);
    let (base, actual) = gtin14.split_at(13);
    match compute_check_digit(base) {
        // `actual` is exactly one ASCII digit because `gtin14` is 14 chars.
        Some(expected) => actual.starts_with(expected),
        None => false,
    }
}

/// Return `true` if the check digit is invalid — the Swedish retail rule.
///
/// Variable-weight items (deli meats, cheese, bulk goods) carry an
/// intentionally wrong check digit so POS systems can recognise that price
/// and weight are encoded in the GTIN itself. By definition this is exactly
/// `!validate(input)`.
///
/// ```
/// use gtin::is_weight_based;
/// assert!(!is_weight_based("7350053850019")); // valid → not weight-based
/// assert!(is_weight_based("7350053850018"));  // invalid → weight-based
/// ```
#[must_use]
pub fn is_weight_based(input: &str) -> bool {
    !validate(input)
}
