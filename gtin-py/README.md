# gtin (Python bindings)

Native Python bindings to the [`gtin`](../gtin) Rust crate, built with
[PyO3](https://pyo3.rs) and [maturin](https://www.maturin.rs). No ctypes, no
subprocess — a compiled extension module you `import gtin`.

## Build & install

```bash
pip install maturin
maturin develop --release    # editable install into the current venv
```

> PyO3 0.21 supports CPython ≤ 3.12. Build inside a venv created with a
> compatible interpreter (e.g. `python3.11 -m venv .venv`).

## Usage

```python
import gtin

gtin.validate("7350053850019")          # True
gtin.with_check_digit("7350053850018")  # "07350053850019"
gtin.strip_padding("00000012345670")    # "12345670"
gtin.detect_format("7350053850019")     # "Ean13"

info = gtin.analyze("7350053850019")
info.gtin14            # "07350053850019"
info.format            # "Ean13"
info.is_valid          # True
repr(info)             # GtinInfo(gtin14='07350053850019', format='Ean13', valid=True)

try:
    gtin.analyze("")
except gtin.GtinError as e:
    print(e)           # "empty input"
```

### Batch functions (GIL released)

Every function has a `*_batch` variant that takes a `list[str]` and returns a
list of the same length. The Rust computation runs with the GIL released, so
these are safe to call from async FastAPI handlers and scale across threads.

```python
gtin.validate_batch(["7350053850019", "7350053850018", ""])
# [True, False, False]

gtin.with_check_digit_batch(["7350053850019", "7350053850018"])
# ["07350053850019", "07350053850019"]

gtin.analyze_batch(["7350053850019", ""])
# [GtinInfo(...), None]   ← None for items that fail to analyze
```

## Test

```bash
maturin develop
pytest tests/
```
