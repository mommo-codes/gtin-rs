# gtin

A Cargo workspace for working with **GTINs** (Global Trade Item Numbers — the
numbers behind barcodes): validation, normalization, format detection, and
rich analysis, with a CLI and Python bindings.

All standard formats share the GS1 Mod-10 check digit algorithm and can be
represented as a zero-padded GTIN-14:

| Format  | Digits | Used for                          |
|---------|--------|-----------------------------------|
| EAN-8   | 8      | Small products, restricted space  |
| UPC-A   | 12     | US/Canada products                |
| EAN-13  | 13     | Global retail products            |
| GTIN-14 | 14     | Cases, pallets, outer packaging   |

## Workspace members

| Crate | What it is |
|-------|------------|
| [`gtin/`](gtin) | The core library — pure Rust, no runtime dependencies, no `unsafe`, no panics. |
| [`gtin-cli/`](gtin-cli) | A pipe-friendly command-line tool (`gtin`) for validating, transforming, and generating GTINs. |
| [`gtin-py/`](gtin-py) | PyO3/maturin bindings so Python (CatalogOS, Polars) can call the library natively. |

`gtin-cli` and `gtin-py` both depend only on the core `gtin` crate.

## Core library (`gtin`)

```rust
use gtin::*;

assert!(validate("7350053850019"));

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

| Function | Returns | Description |
|----------|---------|-------------|
| `clean(input)` | `String` | Strip every non-digit character; leading zeros preserved. |
| `compute_check_digit(base)` | `Option<char>` | GS1 Mod-10 check digit for up to 13 digits; `None` if empty/non-digit. |
| `validate(input)` | `bool` | Whether the GS1 check digit is correct. |
| `with_check_digit(input)` | `Option<String>` | GTIN-14 with the correct check digit appended (corrects wrong ones). |
| `normalize(input)` | `Option<String>` | 14-digit dedup key with last digit forced to `'0'` (not a valid GTIN). |
| `detect_format(input)` | `GtinFormat` | Format of the shortest standard representation. |
| `to_gtin14(input)` | `Option<String>` | Pad to 14 digits; no check-digit recompute. |
| `to_gtin13/12/8(input)` | `Option<String>` | Shorten if the leading digits are all padding zeros. |
| `strip_padding(input)` | `Option<String>` | Shortest valid standard form (EAN-8/UPC-A/EAN-13/GTIN-14). |
| `analyze(input)` | `Result<GtinInfo, GtinError>` | Everything computed in one pass. |

> **Note on weight-based items:** Swedish retail uses an intentionally-wrong
> check digit to flag variable-weight products. The exact business rule is not
> yet defined (it is *not* simply `!validate`), so no `is_weight_based` helper
> is shipped — callers can derive their own signal from `validate` /
> `analyze` until the rule is specified.

## CLI (`gtin-cli`)

```sh
cargo build -p gtin-cli --release   # produces the `gtin` binary
```

```sh
gtin validate 7350053850019       # ✓ valid               (exit 0)
gtin validate 7350053850018       # ✗ invalid — expected: 9, got: 8 (exit 1)
gtin fix "7-350 053.850.019"      # 07350053850019
gtin strip 00000012345670         # 12345670
gtin analyze 7350053850019 --json # {"gtin14":"07350053850019",...}
gtin generate 1000000             # 1M random valid GTIN-14s

# batch mode reads one GTIN per line from stdin (the `-` argument)
cat catalog.txt | gtin fix -
gtin generate 1000000 | gtin validate -   # regression test
```

Exit codes: `0` valid/success, `1` invalid or operation not possible, `2`
error (no digits). Flags: `--json`, `--tsv`, `--quiet`, `--color`,
`--no-color`.

## Python bindings (`gtin-py`)

```sh
cd gtin-py
python3.11 -m venv .venv && source .venv/bin/activate   # PyO3 0.21 ⇒ CPython ≤ 3.12
pip install maturin && maturin develop --release
```

```python
import gtin
gtin.validate("7350053850019")               # True
gtin.analyze("7350053850019").format          # "Ean13"
gtin.validate_batch(["7350053850019", ""])    # [True, False]  (GIL released)
```

See [`gtin-py/README.md`](gtin-py/README.md) for the full Python API.

## Testing

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
( cd gtin-py && maturin develop && pytest tests/ )
```

The core property suite asserts five invariants over generated inputs
(100k cases each), including that `validate(with_check_digit(b))` always holds
and that corrupting a check digit always invalidates the GTIN.

## License

MIT.
