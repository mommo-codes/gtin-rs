//! Normalization to a dedup key and check-digit correction.

use crate::check::compute_check_digit;
use crate::format::to_gtin14;

/// Return a valid GTIN-14 with the correct GS1 check digit computed and
/// appended. The input is cleaned and padded first. Returns `None` if the
/// input has no digits.
///
/// This **corrects** a wrong check digit — it does not preserve the original.
/// If you need to detect weight-based items, call
/// [`is_weight_based`](crate::is_weight_based) *before* this.
///
/// ```
/// use gtin::with_check_digit;
/// assert_eq!(with_check_digit("7350053850019"), Some("07350053850019".to_string()));
/// assert_eq!(with_check_digit("7350053850018"), Some("07350053850019".to_string())); // corrected
/// assert_eq!(with_check_digit("012345678905"), Some("00012345678905".to_string()));
/// assert_eq!(with_check_digit("12345670"), Some("00000012345670".to_string()));
/// assert_eq!(with_check_digit("7-350-053-850-019"), Some("07350053850019".to_string()));
/// assert_eq!(with_check_digit("0000000000000"), Some("00000000000000".to_string()));
/// assert_eq!(with_check_digit(""), None);
/// ```
#[must_use]
pub fn with_check_digit(input: &str) -> Option<String> {
    let g14 = to_gtin14(input)?;
    let base = &g14[..13];
    let check = compute_check_digit(base)?;
    let mut out = String::with_capacity(14);
    out.push_str(base);
    out.push(check);
    Some(out)
}

/// Return a 14-digit lookup key whose last digit is always `'0'`.
///
/// This is **not** a valid GTIN — it is a stable key for deduplication and
/// map lookups, matching `normalizeGtin()` in the JS source. Returns `None`
/// if the input has no digits.
///
/// ```
/// use gtin::normalize;
/// assert_eq!(normalize("7350053850019"), Some("07350053850010".to_string()));
/// assert_eq!(normalize("07350053850019"), Some("07350053850010".to_string()));
/// assert_eq!(normalize(""), None);
/// ```
#[must_use]
pub fn normalize(input: &str) -> Option<String> {
    let g14 = to_gtin14(input)?;
    let mut out = g14[..13].to_string();
    out.push('0');
    Some(out)
}
