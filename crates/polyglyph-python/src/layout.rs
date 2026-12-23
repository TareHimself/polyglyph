use polyglyph::SizeHit;
use pyo3::prelude::*;
use pyo3::types::PyTuple;

use crate::errors::FitError;
use crate::font::Font;
use crate::options::FitOptions;
use crate::region::Region;

#[pyclass(frozen, get_all, module = "polyglyph")]
pub struct Layout {
    size: f32,
    /// Which end of the size range was reached: "max", "between" or "min".
    size_hit: &'static str,
    lines: Py<PyTuple>,
}

#[pyclass(frozen, get_all, module = "polyglyph")]
pub struct Line {
    text: String,
    /// Spaces between words have no glyph here.
    glyphs: Py<PyTuple>,
}

/// Placed by its origin on the baseline, with y pointing down.
#[pyclass(frozen, get_all, module = "polyglyph")]
pub struct Glyph {
    id: u32,
    x: f32,
    y: f32,
}

/// Finds the largest font size at which `text` fits in `region`, and places every letter.
///
/// With `vertical="center"`, it is the largest size that fits close to the middle. If no size does, it
/// is the largest that fits anywhere.
#[pyfunction]
pub fn fit(
    py: Python<'_>,
    region: &Bound<'_, Region>,
    text: &str,
    font: &Bound<'_, Font>,
    options: &Bound<'_, FitOptions>,
) -> PyResult<Layout> {
    let region = &region.get().inner;
    let font = &font.get().inner;
    let options = &options.get().inner;
    let fitted = py.detach(|| polyglyph::fit(region, text, font, options));
    match fitted {
        Ok(layout) => Layout::new(py, layout),
        Err(error) => Err(FitError::raised(py, &error)?),
    }
}

impl Layout {
    pub fn new(py: Python<'_>, layout: polyglyph::Layout) -> PyResult<Self> {
        let lines: Vec<Line> = layout
            .lines
            .into_iter()
            .map(|line| Line::new(py, line))
            .collect::<PyResult<_>>()?;
        Ok(Self {
            size: layout.size,
            size_hit: match layout.size_hit {
                SizeHit::Max => "max",
                SizeHit::Between => "between",
                SizeHit::Min => "min",
            },
            lines: PyTuple::new(py, lines)?.unbind(),
        })
    }
}

impl Line {
    fn new(py: Python<'_>, line: polyglyph::Line) -> PyResult<Self> {
        let glyphs = line.glyphs.into_iter().map(|glyph| Glyph {
            id: glyph.id,
            x: glyph.x,
            y: glyph.y,
        });
        Ok(Self {
            text: line.text,
            glyphs: PyTuple::new(py, glyphs.collect::<Vec<_>>())?.unbind(),
        })
    }
}
