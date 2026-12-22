use std::fmt::Display;

use pyo3::exceptions::{PyOverflowError, PyValueError};
use pyo3::prelude::*;

/// Python numbers have no largest value. One that is too large for Rust still gets the message that
/// says what is allowed.
pub enum WholeNumber {
    Fits(i64),
    TooLarge(String),
}

/// A number that is too large for Rust becomes infinite.
#[derive(Clone, Copy)]
pub struct Number(pub f32);

pub fn refused(reason: impl Display) -> PyErr {
    PyValueError::new_err(reason.to_string())
}

impl WholeNumber {
    /// `allowed` completes the message "7 is not ...".
    pub fn within<T: TryFrom<i64>>(self, allowed: &str) -> PyResult<T> {
        let (converted, written) = match self {
            Self::Fits(value) => (T::try_from(value).ok(), value.to_string()),
            Self::TooLarge(written) => (None, written),
        };
        converted.ok_or_else(|| refused(format!("{written} is not {allowed}")))
    }
}

impl<'py> FromPyObject<'_, 'py> for WholeNumber {
    type Error = PyErr;

    fn extract(value: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        match value.extract::<i64>() {
            Ok(fits) => Ok(Self::Fits(fits)),
            Err(error) if error.is_instance_of::<PyOverflowError>(value.py()) => {
                Ok(Self::TooLarge(value.to_string()))
            }
            Err(error) => Err(error),
        }
    }
}

impl<'py> FromPyObject<'_, 'py> for Number {
    type Error = PyErr;

    fn extract(value: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        match value.extract::<f32>() {
            Ok(fits) => Ok(Self(fits)),
            Err(error) if error.is_instance_of::<PyOverflowError>(value.py()) => {
                let negative = value.lt(0)?;
                Ok(Self(if negative {
                    f32::NEG_INFINITY
                } else {
                    f32::INFINITY
                }))
            }
            Err(error) => Err(error),
        }
    }
}
