# gtin

A small, fast, dependency-free Rust crate for working with **GTINs** (Global
Trade Item Numbers — the numbers behind barcodes): validation, normalization,
format detection, and rich analysis.

All standard formats share the GS1 Mod-10 check digit algorithm and can be
represented as a zero-padded GTIN-14:

| Format  | Digits | Used for                          |
|---------|--------|-----------------------------------|
| EAN-8   | 8      | Small products, restricted space  |
| UPC-A   | 12     | US/Canada products                |
| EAN-13  | 13     | Global retail products            |
| GTIN-14 | 14     | Cases, pallets, outer packaging   |

- **No runtime dependencies** — pure Rust (`proptest` is dev-only).
- **No `unsafe`**, no panics on any input, no async, no I/O.
- Designed to be wrapped with PyO3/maturin and used from Polars for batch
  catalog validation in [CatalogOS](https://catalogos.se).

## Install

```toml
[dependencies]
gtin = "0.1"
```

## Quick start

```rust
use gtin::*;

assert!(validate("7350053850019"));
assert!(is_weight_based("7350053850018")); // intentionally-wrong check digit

// Correct / append a check digit and pad to GTIN-14.
assert_eq!(with_check_digit("7350053850018"), Some("07350053850019".to_string()));

// Strip insignificant padding back to the shortest standard form.
assert_eq!(strip_padding("00000012345670"), Some("12345670".to_string()));

// One call for everything.
let info = analyze("7350053850019").unwrap();
assert_eq!(info.format, GtinFormat::Ean13);
assert_eq!(info.canonical, "7350053850019");
assert!(info.is_valid);
```

## API

| Function | Returns | Description |
|----------|---------|-------------|
| `clean(input)` | `String` | Strip every non-digit character; leading zeros preserved. |
| `compute_check_digit(base)` | `Option<char>` | GS1 Mod-10 check digit for up to 13 digits; `None` if empty/non-digit. |
| `validate(input)` | `bool` | Whether the GS1 check digit is correct. |
| `is_weight_based(input)` | `bool` | `!validate(input)` — the Swedish weight-priced item rule. |
| `with_check_digit(input)` | `Option<String>` | GTIN-14 with the correct check digit appended (corrects wrong ones). |
| `normalize(input)` | `Option<String>` | 14-digit dedup key with last digit forced to `'0'` (not a valid GTIN). |
| `detect_format(input)` | `GtinFormat` | Format of the shortest standard representation. |
| `to_gtin14(input)` | `Option<String>` | Pad to 14 digits; no check-digit recompute. |
| `to_gtin13/12/8(input)` | `Option<String>` | Shorten if the leading digits are all padding zeros. |
| `strip_padding(input)` | `Option<String>` | Shortest valid standard form (EAN-8/UPC-A/EAN-13/GTIN-14). |
| `analyze(input)` | `Result<GtinInfo, GtinError>` | Everything computed in one pass. |

### The Swedish weight-based rule

In Nordic retail, variable-weight items (deli meats, cheese, bulk goods) carry
an **intentionally wrong check digit** so the POS system recognises that price
and weight are encoded directly in the GTIN rather than looked up. This is a
business rule, not a GS1 standard:

```rust
use gtin::is_weight_based;
assert_eq!(is_weight_based("7350053850018"), true);  // weight-priced item
assert_eq!(is_weight_based("7350053850019"), false); // ordinary product
```

### `GtinInfo` (from `analyze`)

```rust
use gtin::{analyze, GtinFormat};
let info = analyze("7350053850018").unwrap();
assert_eq!(info.raw,                  "7350053850018");
assert_eq!(info.digits,               "7350053850018");
assert_eq!(info.gtin14,               "07350053850018");
assert_eq!(info.canonical,            "7350053850018");
assert_eq!(info.format,               GtinFormat::Ean13);
assert_eq!(info.is_valid,             false);
assert_eq!(info.is_weight_based,      true);
assert_eq!(info.check_digit,          '8');
assert_eq!(info.expected_check_digit, '9');
```

## Error handling

- String-transforming functions return `Option<String>` and yield `None`
  **only** when the input has no digits at all.
- `analyze()` returns `Result<GtinInfo, GtinError>` — `Empty` (no digits) or
  `TooLong` (more than 14 significant digits).
- `validate()` and `is_weight_based()` always return `bool`; they never fail.
- No function panics on any input — empty strings, pure non-digit strings,
  very long strings, and unusual Unicode are all handled.

## Testing

```sh
cargo test          # unit + doc tests
cargo test --test stress   # property tests (100k cases per invariant)
cargo clippy --all-targets # zero warnings
```

The property suite asserts six invariants over generated inputs, including
that `validate(with_check_digit(b))` always holds and that corrupting a check
digit always invalidates the GTIN.

## License

Licensed under either of MIT or Apache-2.0 at your option.
