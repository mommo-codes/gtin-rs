//! Format detection and padding/stripping conversions between the standard
//! GTIN lengths.

use crate::clean::{clean, pad_left};
use crate::types::GtinFormat;

/// Strip leading zeros, returning the significant digits. A string of only
/// zeros collapses to a single `"0"` so it can still be padded.
fn significant(digits: &str) -> &str {
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() {
        "0"
    } else {
        trimmed
    }
}

/// Detect the format from the shortest meaningful (standard) representation,
/// i.e. the length of the [`strip_padding`] result.
///
/// | Canonical length | Format    |
/// |------------------|-----------|
/// | 8                | `Ean8`    |
/// | 12               | `UpcA`    |
/// | 13               | `Ean13`   |
/// | 14               | `Gtin14`  |
/// | empty / too long | `Unknown` |
///
/// ```
/// use gtin::{detect_format, GtinFormat};
/// assert_eq!(detect_format("7350053850019"), GtinFormat::Ean13);
/// assert_eq!(detect_format("07350053850019"), GtinFormat::Ean13);
/// assert_eq!(detect_format("00012345678905"), GtinFormat::UpcA);
/// assert_eq!(detect_format("00000012345670"), GtinFormat::Ean8);
/// assert_eq!(detect_format("99999999999990"), GtinFormat::Gtin14);
/// assert_eq!(detect_format(""), GtinFormat::Unknown);
/// ```
#[must_use]
pub fn detect_format(input: &str) -> GtinFormat {
    match strip_padding(input) {
        Some(canonical) => match canonical.len() {
            8 => GtinFormat::Ean8,
            12 => GtinFormat::UpcA,
            13 => GtinFormat::Ean13,
            14 => GtinFormat::Gtin14,
            _ => GtinFormat::Unknown,
        },
        None => GtinFormat::Unknown,
    }
}

/// Pad to 14 digits with leading zeros. Does **not** recompute the check
/// digit. Returns `None` if the input has no digits or more than 14
/// significant digits.
///
/// ```
/// use gtin::to_gtin14;
/// assert_eq!(to_gtin14("7350053850019"), Some("07350053850019".to_string()));
/// assert_eq!(to_gtin14("12345670"), Some("00000012345670".to_string()));
/// assert_eq!(to_gtin14("99999999999999"), Some("99999999999999".to_string()));
/// assert_eq!(to_gtin14(""), None);
/// ```
#[must_use]
pub fn to_gtin14(input: &str) -> Option<String> {
    let digits = clean(input);
    if digits.is_empty() {
        return None;
    }
    let sig = significant(&digits);
    if sig.len() > 14 {
        return None;
    }
    Some(pad_left(sig, 14))
}

/// Represent as 13 digits. Succeeds only if the GTIN-14 form starts with
/// `'0'` (the leading digit is padding, not content).
///
/// ```
/// use gtin::to_gtin13;
/// assert_eq!(to_gtin13("07350053850019"), Some("7350053850019".to_string()));
/// assert_eq!(to_gtin13("12345670"), Some("0000012345670".to_string()));
/// assert_eq!(to_gtin13("99999999999990"), None);
/// assert_eq!(to_gtin13(""), None);
/// ```
#[must_use]
pub fn to_gtin13(input: &str) -> Option<String> {
    let g14 = to_gtin14(input)?;
    g14.strip_prefix('0').map(str::to_string)
}

/// Represent as 12 digits (UPC-A). Succeeds only if the first two digits of
/// the GTIN-14 form are both `'0'`.
///
/// ```
/// use gtin::to_gtin12;
/// assert_eq!(to_gtin12("00012345678905"), Some("012345678905".to_string()));
/// assert_eq!(to_gtin12("07350053850019"), None);
/// assert_eq!(to_gtin12(""), None);
/// ```
#[must_use]
pub fn to_gtin12(input: &str) -> Option<String> {
    let g14 = to_gtin14(input)?;
    g14.strip_prefix("00").map(str::to_string)
}

/// Represent as 8 digits (EAN-8). Succeeds only if the first six digits of
/// the GTIN-14 form are all `'0'`.
///
/// ```
/// use gtin::to_gtin8;
/// assert_eq!(to_gtin8("00000012345670"), Some("12345670".to_string()));
/// assert_eq!(to_gtin8("07350053850019"), None);
/// assert_eq!(to_gtin8(""), None);
/// ```
#[must_use]
pub fn to_gtin8(input: &str) -> Option<String> {
    let g14 = to_gtin14(input)?;
    g14.strip_prefix("000000").map(str::to_string)
}

/// Strip leading zeros down to the shortest valid standard representation
/// (EAN-8, UPC-A, EAN-13, or GTIN-14). Does **not** recompute the check
/// digit. Returns `None` if the input has no digits.
///
/// ```
/// use gtin::strip_padding;
/// assert_eq!(strip_padding("00000012345670"), Some("12345670".to_string()));
/// assert_eq!(strip_padding("00012345678905"), Some("012345678905".to_string()));
/// assert_eq!(strip_padding("07350053850019"), Some("7350053850019".to_string()));
/// assert_eq!(strip_padding("99999999999997"), Some("99999999999997".to_string()));
/// assert_eq!(strip_padding("00045716239"), Some("45716239".to_string()));
/// assert_eq!(strip_padding(""), None);
/// ```
#[must_use]
pub fn strip_padding(input: &str) -> Option<String> {
    let g14 = to_gtin14(input)?;
    if let Some(ean8) = g14.strip_prefix("000000") {
        Some(ean8.to_string()) // EAN-8
    } else if let Some(upca) = g14.strip_prefix("00") {
        Some(upca.to_string()) // UPC-A
    } else if let Some(ean13) = g14.strip_prefix('0') {
        Some(ean13.to_string()) // EAN-13
    } else {
        Some(g14) // GTIN-14, can't strip
    }
}
