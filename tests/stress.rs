//! Property-based stress tests. Each invariant runs a minimum of 100,000
//! generated cases (the C library's stress test ran ~7M GTINs/sec; these
//! invariants assert *correctness* rather than throughput).

use gtin::*;
use proptest::prelude::*;

/// Shared config: 100k cases per invariant, per the spec.
fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 100_000,
        ..ProptestConfig::default()
    }
}

proptest! {
    #![proptest_config(config())]

    /// Invariant 1 — Validity: appending the computed check digit to any
    /// 13-digit base yields a GTIN that validates.
    #[test]
    fn invariant_validity(base in "[0-9]{13}") {
        let gtin = with_check_digit(&base).expect("13 digits is non-empty");
        prop_assert!(validate(&gtin), "with_check_digit({base}) = {gtin} did not validate");
    }

    /// Invariant 2 — Round-trip: re-applying with_check_digit is a no-op.
    #[test]
    fn invariant_with_check_digit_idempotent(x in "[0-9]{1,14}") {
        let once = with_check_digit(&x).expect("non-empty");
        let twice = with_check_digit(&once).expect("non-empty");
        prop_assert_eq!(twice, once);
    }

    /// Invariant 3 — Corrupt-reject: flipping the check digit by +1 mod 10
    /// of any valid GTIN always produces an invalid GTIN.
    #[test]
    fn invariant_corrupt_reject(base in "[0-9]{13}") {
        let gtin = with_check_digit(&base).expect("non-empty");
        let mut bytes = gtin.into_bytes();
        let last = bytes.len() - 1;
        let flipped = (bytes[last] - b'0' + 1) % 10;
        bytes[last] = b'0' + flipped;
        let corrupted = String::from_utf8(bytes).expect("ascii digits");
        prop_assert!(!validate(&corrupted), "{corrupted} should be invalid");
    }

    /// Invariant 4 — Normalize is stable (idempotent).
    #[test]
    fn invariant_normalize_idempotent(x in "[0-9]{1,14}") {
        let once = normalize(&x).expect("non-empty");
        let twice = normalize(&once).expect("non-empty");
        prop_assert_eq!(twice, once);
    }

    /// Invariant 5 — is_weight_based is the complement of validate, for ANY
    /// input (including non-digit and empty strings).
    #[test]
    fn invariant_weight_based_complement(x in ".*") {
        prop_assert_eq!(is_weight_based(&x), !validate(&x));
    }

    /// Invariant 6 — strip_padding round-trips through to_gtin14.
    #[test]
    fn invariant_strip_padding_roundtrip(x in "[0-9]{1,14}") {
        let stripped = strip_padding(&x).expect("non-empty");
        prop_assert_eq!(to_gtin14(&stripped), to_gtin14(&x));
    }
}
