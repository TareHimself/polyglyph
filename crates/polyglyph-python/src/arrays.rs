use numpy::prelude::*;
use numpy::{BorrowError, Element, PyArray, PyReadwriteArray, PyUntypedArray, dtype};
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;

use crate::values::refused;

pub fn has_type<T: Element>(array: &Bound<'_, PyUntypedArray>) -> bool {
    array.dtype().is_equiv_to(&dtype::<T>(array.py()))
}

/// `name` is what the caller knows the array as.
pub fn check_bytes(array: &Bound<'_, PyUntypedArray>, name: &str) -> PyResult<()> {
    if !has_type::<u8>(array) {
        let actual = array.dtype();
        return Err(refused(format!(
            "{name} has to be an array of uint8, not {actual}"
        )));
    }
    check_row_order(array, name)
}

pub fn check_row_order(array: &Bound<'_, PyUntypedArray>, name: &str) -> PyResult<()> {
    if array.is_c_contiguous() {
        Ok(())
    } else {
        Err(refused(format!(
            "{name} has to be stored row by row without gaps. A crop or a transposed array is not, \
             np.ascontiguousarray makes a copy that is"
        )))
    }
}

pub fn check_writeable(array: &Bound<'_, PyUntypedArray>, name: &str) -> PyResult<()> {
    if array.getattr("flags")?.getattr("writeable")?.extract()? {
        Ok(())
    } else {
        Err(refused(format!(
            "{name} is read-only and has to be writeable"
        )))
    }
}

pub fn borrow_for_writing<'py, D: numpy::ndarray::Dimension>(
    array: &Bound<'py, PyArray<u8, D>>,
) -> PyResult<PyReadwriteArray<'py, u8, D>> {
    array.try_readwrite().map_err(cannot_borrow)
}

pub fn cannot_borrow(error: BorrowError) -> PyErr {
    match error {
        BorrowError::AlreadyBorrowed => {
            PyRuntimeError::new_err("another call is drawing on this array")
        }
        other => refused(other),
    }
}
