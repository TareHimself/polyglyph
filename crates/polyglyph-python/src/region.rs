use numpy::prelude::*;
use numpy::{PyArray2, PyUntypedArray};
use pyo3::prelude::*;

use crate::arrays::{cannot_borrow, check_bytes, has_type};
use crate::values::refused;

/// The shape that text has to stay inside.
#[pyclass(frozen, module = "polyglyph")]
pub struct Region {
    pub inner: polyglyph::Region,
}

#[pymethods]
impl Region {
    /// Everything that is not 0 is inside.
    #[staticmethod]
    fn from_mask(mask: &Bound<'_, PyUntypedArray>) -> PyResult<Self> {
        let &[height, width] = mask.shape() else {
            let shape = mask.getattr("shape")?;
            return Err(refused(format!(
                "mask has to have the shape (height, width), not {shape}"
            )));
        };
        let pixels = if has_type::<bool>(mask) {
            mask.call_method1("view", ("uint8",))?.cast_into()?
        } else {
            mask.clone()
        };
        check_bytes(&pixels, "mask")?;
        let pixels = pixels.cast::<PyArray2<u8>>()?;
        let pixels = pixels.try_readonly().map_err(cannot_borrow)?;
        let inner = polyglyph::Region::from_mask(width, height, pixels.as_slice()?);
        Ok(Self {
            inner: inner.map_err(refused)?,
        })
    }

    /// Takes the corners as x, y pairs, in order. The last corner joins the first.
    #[staticmethod]
    fn from_polygon(points: &Bound<'_, PyAny>) -> PyResult<Self> {
        let inner = polyglyph::Region::from_polygon(&corners(points)?);
        Ok(Self {
            inner: inner.map_err(refused)?,
        })
    }
}

fn corners(points: &Bound<'_, PyAny>) -> PyResult<Vec<(f32, f32)>> {
    let numpy = points.py().import("numpy")?;
    let points = numpy.call_method1("asarray", (points,))?;
    let kind: String = points.getattr("dtype")?.getattr("kind")?.extract()?;
    let shape: Vec<usize> = points.getattr("shape")?.extract()?;
    if !matches!(kind.as_str(), "i" | "u" | "f") || !matches!(shape[..], [_, 2]) {
        return Err(refused(format!(
            "points has to hold numbers with the shape (count, 2), not {} with the shape {}",
            points.getattr("dtype")?,
            points.getattr("shape")?
        )));
    }
    let points = points.call_method1("astype", ("float64",))?;
    let points = points.cast::<PyArray2<f64>>()?.try_readonly()?;
    let rows = points.as_array();
    Ok(rows
        .rows()
        .into_iter()
        .map(|point| (narrow(point[0]), narrow(point[1])))
        .collect())
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a number too large for f32 becomes infinite, which a region refuses"
)]
fn narrow(coordinate: f64) -> f32 {
    coordinate as f32
}
