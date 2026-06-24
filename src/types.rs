//! Core types for the crate: [`GtinFormat`], [`GtinError`], and [`GtinInfo`].

use std::fmt;

/// The standard GS1 GTIN formats, distinguished by significant digit count.
///
/// The format is determined by the *shortest meaningful* representation of a
/// GTIN — i.e. after stripping insignificant leading zeros.
///
/// ```
/// use gtin::GtinFormat;
/// assert_eq!(GtinFormat::Ean13.to_string(), "EAN-13");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GtinFormat {
    /// 8 significant digits — small products, restricted space.
    Ean8,
    /// 12 significant digits — US/Canada products (UPC-A).
    UpcA,
    /// 13 significant digits — global retail products.
    Ean13,
    /// 14 significant digits — cases, pallets, outer packaging.
    Gtin14,
    /// Anything else (non-standard significant length).
    Unknown,
}

impl fmt::Display for GtinFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            GtinFormat::Ean8 => "EAN-8",
            GtinFormat::UpcA => "UPC-A",
            GtinFormat::Ean13 => "EAN-13",
            GtinFormat::Gtin14 => "GTIN-14",
            GtinFormat::Unknown => "Unknown",
        };
        f.write_str(s)
    }
}

/// Errors returned by [`analyze`](crate::analyze), the one function that
/// performs full structured validation.
///
/// ```
/// use gtin::GtinError;
/// assert_eq!(GtinError::Empty.to_string(), "input contained no digits");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GtinError {
    /// The input had no digits at all.
    Empty,
    /// The input had more than 14 significant digits.
    TooLong,
    /// The cleaned digit count was not one of {8, 12, 13, 14}.
    InvalidLength(usize),
}

impl fmt::Display for GtinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GtinError::Empty => f.write_str("input contained no digits"),
            GtinError::TooLong => f.write_str("input had more than 14 significant digits"),
            GtinError::InvalidLength(n) => {
                write!(f, "digit count {n} is not a valid GTIN length (expected 8, 12, 13, or 14)")
            }
        }
    }
}

impl std::error::Error for GtinError {}

/// A rich, fully-computed description of a GTIN, produced by
/// [`analyze`](crate::analyze).
///
/// Every field is computed in a single pass so callers can inspect the raw
/// input, its canonical form, the detected format, and validation state
/// without re-running the individual helpers.
///
/// ```
/// use gtin::{analyze, GtinFormat};
/// let info = analyze("7350053850019").unwrap();
/// assert_eq!(info.gtin14, "07350053850019");
/// assert_eq!(info.format, GtinFormat::Ean13);
/// assert!(info.is_valid);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GtinInfo {
    /// Original input, untouched.
    pub raw: String,
    /// Cleaned input (digits only, leading zeros preserved).
    pub digits: String,
    /// Always 14 digits, left-padded with zeros.
    pub gtin14: String,
    /// Shortest standard form (the `strip_padding` result).
    pub canonical: String,
    /// Detected format of `canonical`.
    pub format: GtinFormat,
    /// Whether the check digit is correct.
    pub is_valid: bool,
    /// `!is_valid` — the Swedish POS weight-based item rule.
    pub is_weight_based: bool,
    /// The actual last digit of `gtin14`.
    pub check_digit: char,
    /// What the check digit should be per GS1 Mod-10.
    pub expected_check_digit: char,
}

impl fmt::Display for GtinInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({}, {}{})",
            self.canonical,
            self.format,
            if self.is_valid { "valid" } else { "invalid" },
            if self.is_weight_based {
                ", weight-based"
            } else {
                ""
            }
        )
    }
}
