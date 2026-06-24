//! PyO3 bindings for the `gtin` crate.
//!
//! Exposes every core function plus batch variants that release the GIL, so
//! CatalogOS (FastAPI/Python) and Polars can call the Rust library natively.

use pyo3::create_exception;
use pyo3::prelude::*;

// ── GtinError exception ────────────────────────────────────────────────

create_exception!(gtin, GtinError, pyo3::exceptions::PyValueError);

/// Map a core [`gtin_core::GtinError`] to a Python `GtinError`, computing the
/// digit count for the too-long message.
fn err_to_py(input: &str, e: &gtin_core::GtinError) -> PyErr {
    let msg = match e {
        gtin_core::GtinError::Empty => "empty input".to_string(),
        gtin_core::GtinError::TooLong => {
            let n = gtin_core::clean(input).trim_start_matches('0').len();
            format!("input too long ({n} digits, max 14)")
        }
        gtin_core::GtinError::InvalidLength(n) => format!("invalid length: {n} digits"),
    };
    GtinError::new_err(msg)
}

/// The canonical string name for a format, matching the Rust enum variants.
fn format_name(f: &gtin_core::GtinFormat) -> &'static str {
    match f {
        gtin_core::GtinFormat::Ean8 => "Ean8",
        gtin_core::GtinFormat::UpcA => "UpcA",
        gtin_core::GtinFormat::Ean13 => "Ean13",
        gtin_core::GtinFormat::Gtin14 => "Gtin14",
        gtin_core::GtinFormat::Unknown => "Unknown",
    }
}

// ── GtinInfo pyclass ───────────────────────────────────────────────────

/// Rich analysis result. Mirrors `gtin_core::GtinInfo` with Python-friendly types
/// (format as a string, check digits as single-character strings).
#[pyclass]
#[derive(Clone, PartialEq, Eq)]
struct GtinInfo {
    raw: String,
    digits: String,
    gtin14: String,
    canonical: String,
    format: String,
    is_valid: bool,
    check_digit: String,
    expected_check_digit: String,
}

impl GtinInfo {
    fn from_core(info: &gtin_core::GtinInfo) -> Self {
        GtinInfo {
            raw: info.raw.clone(),
            digits: info.digits.clone(),
            gtin14: info.gtin14.clone(),
            canonical: info.canonical.clone(),
            format: format_name(&info.format).to_string(),
            is_valid: info.is_valid,
            check_digit: info.check_digit.to_string(),
            expected_check_digit: info.expected_check_digit.to_string(),
        }
    }
}

#[pymethods]
impl GtinInfo {
    #[getter]
    fn raw(&self) -> &str {
        &self.raw
    }
    #[getter]
    fn digits(&self) -> &str {
        &self.digits
    }
    #[getter]
    fn gtin14(&self) -> &str {
        &self.gtin14
    }
    #[getter]
    fn canonical(&self) -> &str {
        &self.canonical
    }
    #[getter]
    fn format(&self) -> &str {
        &self.format
    }
    #[getter]
    fn is_valid(&self) -> bool {
        self.is_valid
    }
    #[getter]
    fn check_digit(&self) -> &str {
        &self.check_digit
    }
    #[getter]
    fn expected_check_digit(&self) -> &str {
        &self.expected_check_digit
    }

    fn __repr__(&self) -> String {
        format!(
            "GtinInfo(gtin14='{}', format='{}', valid={})",
            self.gtin14,
            self.format,
            if self.is_valid { "True" } else { "False" }
        )
    }

    fn __str__(&self) -> String {
        self.__repr__()
    }

    fn __eq__(&self, other: &Self) -> bool {
        self == other
    }
}

// ── core single-item functions ─────────────────────────────────────────

#[pyfunction]
fn clean(input: &str) -> String {
    gtin_core::clean(input)
}

#[pyfunction]
fn validate(input: &str) -> bool {
    gtin_core::validate(input)
}

#[pyfunction]
fn normalize(input: &str) -> Option<String> {
    gtin_core::normalize(input)
}

#[pyfunction]
fn with_check_digit(input: &str) -> Option<String> {
    gtin_core::with_check_digit(input)
}

#[pyfunction]
fn compute_check_digit(base: &str) -> Option<String> {
    gtin_core::compute_check_digit(base).map(|c| c.to_string())
}

#[pyfunction]
fn strip_padding(input: &str) -> Option<String> {
    gtin_core::strip_padding(input)
}

#[pyfunction]
fn to_gtin14(input: &str) -> Option<String> {
    gtin_core::to_gtin14(input)
}

#[pyfunction]
fn to_gtin13(input: &str) -> Option<String> {
    gtin_core::to_gtin13(input)
}

#[pyfunction]
fn to_gtin12(input: &str) -> Option<String> {
    gtin_core::to_gtin12(input)
}

#[pyfunction]
fn to_gtin8(input: &str) -> Option<String> {
    gtin_core::to_gtin8(input)
}

#[pyfunction]
fn detect_format(input: &str) -> String {
    format_name(&gtin_core::detect_format(input)).to_string()
}

#[pyfunction]
fn analyze(input: &str) -> PyResult<GtinInfo> {
    match gtin_core::analyze(input) {
        Ok(info) => Ok(GtinInfo::from_core(&info)),
        Err(e) => Err(err_to_py(input, &e)),
    }
}

// ── batch functions (GIL released for the Rust computation) ────────────

#[pyfunction]
fn clean_batch(py: Python<'_>, items: Vec<String>) -> Vec<String> {
    py.allow_threads(|| items.iter().map(|s| gtin_core::clean(s)).collect())
}

#[pyfunction]
fn validate_batch(py: Python<'_>, items: Vec<String>) -> Vec<bool> {
    py.allow_threads(|| items.iter().map(|s| gtin_core::validate(s)).collect())
}

#[pyfunction]
fn normalize_batch(py: Python<'_>, items: Vec<String>) -> Vec<Option<String>> {
    py.allow_threads(|| items.iter().map(|s| gtin_core::normalize(s)).collect())
}

#[pyfunction]
fn with_check_digit_batch(py: Python<'_>, items: Vec<String>) -> Vec<Option<String>> {
    py.allow_threads(|| items.iter().map(|s| gtin_core::with_check_digit(s)).collect())
}

#[pyfunction]
fn compute_check_digit_batch(py: Python<'_>, items: Vec<String>) -> Vec<Option<String>> {
    py.allow_threads(|| {
        items
            .iter()
            .map(|s| gtin_core::compute_check_digit(s).map(|c| c.to_string()))
            .collect()
    })
}

#[pyfunction]
fn strip_padding_batch(py: Python<'_>, items: Vec<String>) -> Vec<Option<String>> {
    py.allow_threads(|| items.iter().map(|s| gtin_core::strip_padding(s)).collect())
}

#[pyfunction]
fn to_gtin14_batch(py: Python<'_>, items: Vec<String>) -> Vec<Option<String>> {
    py.allow_threads(|| items.iter().map(|s| gtin_core::to_gtin14(s)).collect())
}

#[pyfunction]
fn to_gtin13_batch(py: Python<'_>, items: Vec<String>) -> Vec<Option<String>> {
    py.allow_threads(|| items.iter().map(|s| gtin_core::to_gtin13(s)).collect())
}

#[pyfunction]
fn to_gtin12_batch(py: Python<'_>, items: Vec<String>) -> Vec<Option<String>> {
    py.allow_threads(|| items.iter().map(|s| gtin_core::to_gtin12(s)).collect())
}

#[pyfunction]
fn to_gtin8_batch(py: Python<'_>, items: Vec<String>) -> Vec<Option<String>> {
    py.allow_threads(|| items.iter().map(|s| gtin_core::to_gtin8(s)).collect())
}

#[pyfunction]
fn detect_format_batch(py: Python<'_>, items: Vec<String>) -> Vec<String> {
    py.allow_threads(|| {
        items
            .iter()
            .map(|s| format_name(&gtin_core::detect_format(s)).to_string())
            .collect()
    })
}

/// Returns `None` for items that fail (empty/too long) so the output list is
/// always the same length as the input list.
#[pyfunction]
fn analyze_batch(py: Python<'_>, items: Vec<String>) -> Vec<Option<GtinInfo>> {
    py.allow_threads(|| {
        items
            .iter()
            .map(|s| gtin_core::analyze(s).ok().map(|info| GtinInfo::from_core(&info)))
            .collect()
    })
}

// ── module registration ────────────────────────────────────────────────

#[pymodule]
fn gtin(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(clean, m)?)?;
    m.add_function(wrap_pyfunction!(validate, m)?)?;
    m.add_function(wrap_pyfunction!(normalize, m)?)?;
    m.add_function(wrap_pyfunction!(with_check_digit, m)?)?;
    m.add_function(wrap_pyfunction!(compute_check_digit, m)?)?;
    m.add_function(wrap_pyfunction!(strip_padding, m)?)?;
    m.add_function(wrap_pyfunction!(to_gtin14, m)?)?;
    m.add_function(wrap_pyfunction!(to_gtin13, m)?)?;
    m.add_function(wrap_pyfunction!(to_gtin12, m)?)?;
    m.add_function(wrap_pyfunction!(to_gtin8, m)?)?;
    m.add_function(wrap_pyfunction!(detect_format, m)?)?;
    m.add_function(wrap_pyfunction!(analyze, m)?)?;

    m.add_function(wrap_pyfunction!(clean_batch, m)?)?;
    m.add_function(wrap_pyfunction!(validate_batch, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_batch, m)?)?;
    m.add_function(wrap_pyfunction!(with_check_digit_batch, m)?)?;
    m.add_function(wrap_pyfunction!(compute_check_digit_batch, m)?)?;
    m.add_function(wrap_pyfunction!(strip_padding_batch, m)?)?;
    m.add_function(wrap_pyfunction!(to_gtin14_batch, m)?)?;
    m.add_function(wrap_pyfunction!(to_gtin13_batch, m)?)?;
    m.add_function(wrap_pyfunction!(to_gtin12_batch, m)?)?;
    m.add_function(wrap_pyfunction!(to_gtin8_batch, m)?)?;
    m.add_function(wrap_pyfunction!(detect_format_batch, m)?)?;
    m.add_function(wrap_pyfunction!(analyze_batch, m)?)?;

    m.add_class::<GtinInfo>()?;
    m.add("GtinError", m.py().get_type_bound::<GtinError>())?;
    Ok(())
}
