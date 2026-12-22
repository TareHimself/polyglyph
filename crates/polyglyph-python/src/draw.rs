use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};

use crate::canvas::Canvas;
use crate::errors::{DrawError, TextsNotDrawn};
use crate::font::Font;
use crate::layout::Layout;
use crate::options::FitOptions;
use crate::region::Region;
use crate::values::WholeNumber;

/// Three numbers from 0 to 255 each, in the channel order of the canvas.
#[pyclass(frozen, get_all, module = "polyglyph")]
pub struct Colors {
    text: (u8, u8, u8),
    outline: (u8, u8, u8),
}

/// A text and the shape it has to stay inside, in pixels of the canvas.
#[pyclass(frozen, get_all, module = "polyglyph")]
pub struct TextArea {
    region: Py<Region>,
    text: String,
    font: Py<Font>,
    options: Py<FitOptions>,
    colors: Py<Colors>,
}

/// One `Layout` or `DrawError` for each text, in the order of the call.
#[pyclass(frozen, sequence, module = "polyglyph")]
pub struct DrawResults {
    results: Py<PyTuple>,
}

#[pymethods]
impl Colors {
    #[new]
    fn new(text: [WholeNumber; 3], outline: [WholeNumber; 3]) -> PyResult<Self> {
        Ok(Self {
            text: channels(text)?,
            outline: channels(outline)?,
        })
    }
}

fn channels([first, second, third]: [WholeNumber; 3]) -> PyResult<(u8, u8, u8)> {
    let channel = |value: WholeNumber| value.within("a color channel from 0 to 255");
    Ok((channel(first)?, channel(second)?, channel(third)?))
}

#[pymethods]
impl TextArea {
    #[new]
    fn new(
        region: Py<Region>,
        text: String,
        font: Py<Font>,
        options: Py<FitOptions>,
        colors: Py<Colors>,
    ) -> Self {
        Self {
            region,
            text,
            font,
            options,
            colors,
        }
    }
}

impl TextArea {
    fn as_rust(&self) -> polyglyph::TextArea<'_> {
        let (text, outline) = (self.colors.get().text, self.colors.get().outline);
        polyglyph::TextArea {
            region: &self.region.get().inner,
            text: &self.text,
            font: &self.font.get().inner,
            options: self.options.get().inner,
            colors: polyglyph::Colors {
                text: text.into(),
                outline: outline.into(),
            },
        }
    }
}

/// Fits every text in its region and draws it on the canvas.
///
/// A text that cannot be drawn gives a `DrawError` and does not stop the others. Where texts
/// overlap, the later one is on top. Do not touch the arrays of the canvas until this returns.
#[pyfunction]
pub fn draw(canvas: &Bound<'_, Canvas>, areas: &Bound<'_, PyAny>) -> PyResult<DrawResults> {
    let py = canvas.py();
    let areas: Vec<Bound<'_, TextArea>> = areas
        .try_iter()?
        .map(|area| Ok(area?.cast_into()?))
        .collect::<PyResult<_>>()?;
    let areas: Vec<_> = areas.iter().map(|area| area.get().as_rust()).collect();
    let results = canvas.get().draw(py, &areas)?;
    let results: Vec<Bound<'_, PyAny>> = results
        .into_iter()
        .map(|result| match result {
            Ok(layout) => Ok(Bound::new(py, Layout::new(py, layout)?)?.into_any()),
            Err(error) => DrawError::object(py, &error),
        })
        .collect::<PyResult<_>>()?;
    Ok(DrawResults {
        results: PyTuple::new(py, results)?.unbind(),
    })
}

#[pymethods]
impl DrawResults {
    fn __len__(&self, py: Python<'_>) -> usize {
        self.results.bind(py).len()
    }

    fn __getitem__<'py>(&self, index: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        self.results.bind(index.py()).as_any().get_item(index)
    }

    fn __iter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(self.results.bind(py).as_any().try_iter()?.into_any())
    }

    /// The layouts, or one `TextsNotDrawn` that lists every text that was not drawn.
    fn check<'py>(&self, py: Python<'py>) -> PyResult<Vec<Bound<'py, PyAny>>> {
        let failed = PyDict::new(py);
        let mut layouts = Vec::new();
        for (index, result) in self.results.bind(py).iter().enumerate() {
            if result.is_instance_of::<DrawError>() {
                failed.set_item(index, result)?;
            } else {
                layouts.push(result);
            }
        }
        if failed.is_empty() {
            return Ok(layouts);
        }
        let error = py.get_type::<TextsNotDrawn>().call1((failed,))?;
        Err(PyErr::from_value(error))
    }
}
