use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};

/// Why a text does not fit.
#[pyclass(frozen, extends = PyValueError, module = "polyglyph")]
pub struct FitError {
    failure: Failure,
}

/// Why a text was not drawn.
#[pyclass(frozen, extends = PyValueError, module = "polyglyph")]
pub struct DrawError {
    failure: Failure,
}

/// Raised by `DrawResults.check`. All other texts are drawn.
#[pyclass(frozen, extends = PyValueError, module = "polyglyph")]
pub struct TextsNotDrawn {
    /// The position of the text in the call, and why it was not drawn.
    #[pyo3(get)]
    failed: Py<PyDict>,
}

struct Failure {
    message: String,
    reason: String,
    missing_glyphs: Py<PyTuple>,
}

#[pymethods]
impl FitError {
    #[new]
    #[pyo3(signature = (message, reason, missing_glyphs, /))]
    fn new(message: String, reason: String, missing_glyphs: Py<PyTuple>) -> Self {
        let failure = Failure {
            message,
            reason,
            missing_glyphs,
        };
        Self { failure }
    }

    #[getter]
    fn reason(&self) -> &str {
        &self.failure.reason
    }

    #[getter]
    fn missing_glyphs(&self) -> &Py<PyTuple> {
        &self.failure.missing_glyphs
    }

    fn __str__(&self) -> &str {
        &self.failure.message
    }
}

#[pymethods]
impl DrawError {
    #[new]
    #[pyo3(signature = (message, reason, missing_glyphs, /))]
    fn new(message: String, reason: String, missing_glyphs: Py<PyTuple>) -> Self {
        let failure = Failure {
            message,
            reason,
            missing_glyphs,
        };
        Self { failure }
    }

    #[getter]
    fn reason(&self) -> &str {
        &self.failure.reason
    }

    #[getter]
    fn missing_glyphs(&self) -> &Py<PyTuple> {
        &self.failure.missing_glyphs
    }

    fn __str__(&self) -> &str {
        &self.failure.message
    }
}

#[pymethods]
impl TextsNotDrawn {
    #[new]
    #[pyo3(signature = (failed, /))]
    fn new(failed: Py<PyDict>) -> Self {
        Self { failed }
    }

    fn __str__(&self, py: Python<'_>) -> String {
        let failed = self.failed.bind(py);
        let reasons = failed
            .iter()
            .map(|(index, error)| format!("\n  {index}: {error}"));
        let reasons: String = reasons.collect();
        format!("these texts were not drawn:{reasons}")
    }
}

impl FitError {
    pub fn raised(py: Python<'_>, error: &polyglyph::FitError) -> PyResult<PyErr> {
        let arguments = (
            error.to_string(),
            fit_reason(error),
            missing_glyphs(py, error)?,
        );
        let error = py.get_type::<Self>().call1(arguments)?;
        Ok(PyErr::from_value(error))
    }
}

impl DrawError {
    pub fn object<'py>(
        py: Python<'py>,
        error: &polyglyph::DrawError,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (reason, missing) = match error {
            polyglyph::DrawError::Fit(error) => (fit_reason(error), missing_glyphs(py, error)?),
            polyglyph::DrawError::OutsideCanvas => ("outside_canvas", PyTuple::empty(py)),
            polyglyph::DrawError::UnreadableGlyph { .. } => {
                ("unreadable_glyph", PyTuple::empty(py))
            }
        };
        py.get_type::<Self>()
            .call1((error.to_string(), reason, missing))
    }
}

fn fit_reason(error: &polyglyph::FitError) -> &'static str {
    match error {
        polyglyph::FitError::EmptyText => "empty_text",
        polyglyph::FitError::RegionTooSmall => "region_too_small",
        polyglyph::FitError::MissingGlyphs(_) => "missing_glyphs",
        polyglyph::FitError::TooLongAtMinSize => "too_long_at_min_size",
    }
}

fn missing_glyphs<'py>(
    py: Python<'py>,
    error: &polyglyph::FitError,
) -> PyResult<Bound<'py, PyTuple>> {
    match error {
        polyglyph::FitError::MissingGlyphs(letters) => PyTuple::new(py, letters),
        _ => Ok(PyTuple::empty(py)),
    }
}
