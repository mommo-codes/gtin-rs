//! `gtin` — GS1 GTIN validation, normalization, and analysis.
//!
//! A pure-Rust, dependency-free library for working with Global Trade Item
//! Numbers (the numbers behind barcodes): EAN-8, UPC-A, EAN-13, and GTIN-14.
//! All formats share the GS1 Mod-10 check digit algorithm and can be
//! represented as a zero-padded GTIN-14.
//!
//! The crate root re-exports the entire API, so a single glob import is all
//! you need:
//!
//! ```
//! use gtin::*;
//!
//! assert!(validate("7350053850019"));
//! assert_eq!(with_check_digit("7350053850018"), Some("07350053850019".to_string()));
//! assert_eq!(strip_padding("00000012345670"), Some("12345670".to_string()));
//!
//! let info = analyze("7350053850019").unwrap();
//! assert_eq!(info.format, GtinFormat::Ean13);
//! ```
//!
//! # Swedish weight-based items
//!
//! In Nordic retail, variable-weight items carry an intentionally wrong check
//! digit so the POS recognises that price/weight is encoded in the GTIN.
//! [`is_weight_based`] exposes this rule and is always `!validate(input)`.
//!
//! # Error handling
//!
//! String-transforming functions return `Option<String>` and yield `None`
//! only when the input has no digits. [`analyze`] returns
//! `Result<GtinInfo, GtinError>` for structured failures. No function panics
//! on any input.

#![forbid(unsafe_code)]

pub(crate) mod analyze;
pub(crate) mod check;
pub(crate) mod clean;
pub(crate) mod format;
pub(crate) mod normalize;
pub(crate) mod types;

pub use analyze::analyze;
pub use check::{compute_check_digit, is_weight_based, validate};
pub use clean::clean;
pub use format::{detect_format, strip_padding, to_gtin12, to_gtin13, to_gtin14, to_gtin8};
pub use normalize::{normalize, with_check_digit};
pub use types::{GtinError, GtinFormat, GtinInfo};
