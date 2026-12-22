use polyglyph::{
    Distance, HorizontalAlign, Lang, OutlineWidth, Resolution, SizeRange, Tolerance, VerticalAlign,
};
use pyo3::prelude::*;

use crate::values::{Number, WholeNumber, refused};

/// How a text has to fit. Sizes and distances are in pixels, `outline` and `tolerance` in percent.
#[pyclass(frozen, module = "polyglyph")]
pub struct FitOptions {
    pub inner: polyglyph::FitOptions,
}

#[pymethods]
impl FitOptions {
    #[new]
    #[pyo3(
        signature = (
            *, min_size, max_size, tolerance=Number(2.0), resolution=WholeNumber::Fits(256),
            line_gap=Number(0.0), inset=Number(0.0), outline=Number(0.0),
            vertical="center", horizontal="center", hyphenate=None
        ),
        text_signature = "(*, min_size, max_size, tolerance=2.0, resolution=256, line_gap=0.0, \
            inset=0.0, outline=0.0, vertical='center', horizontal='center', hyphenate=None)"
    )]
    #[expect(
        clippy::too_many_arguments,
        reason = "Python callers name each argument"
    )]
    fn new(
        min_size: Number,
        max_size: Number,
        tolerance: Number,
        resolution: WholeNumber,
        line_gap: Number,
        inset: Number,
        outline: Number,
        vertical: &str,
        horizontal: &str,
        hyphenate: Option<&str>,
    ) -> PyResult<Self> {
        let cells = resolution.within("a number of cells from 64 to 4096")?;
        let inner = polyglyph::FitOptions {
            sizes: SizeRange::new(min_size.0, max_size.0).map_err(refused)?,
            tolerance: Tolerance::percent(tolerance.0).map_err(refused)?,
            resolution: Resolution::new(cells).map_err(refused)?,
            line_gap: distance("line_gap", line_gap.0)?,
            inset: distance("inset", inset.0)?,
            outline: OutlineWidth::percent(outline.0).map_err(refused)?,
            vertical: vertical_align(vertical)?,
            horizontal: horizontal_align(horizontal)?,
            hyphenate: hyphenate.map(language).transpose()?,
        };
        Ok(Self { inner })
    }
}

fn distance(name: &str, value: f32) -> PyResult<Distance> {
    Distance::new(value).map_err(|error| refused(format!("{name}: {error}")))
}

fn vertical_align(name: &str) -> PyResult<VerticalAlign> {
    match name {
        "top" => Ok(VerticalAlign::Top),
        "center" => Ok(VerticalAlign::Center),
        "bottom" => Ok(VerticalAlign::Bottom),
        _ => Err(refused(format!(
            "vertical has to be \"top\", \"center\" or \"bottom\", not {name:?}"
        ))),
    }
}

fn horizontal_align(name: &str) -> PyResult<HorizontalAlign> {
    match name {
        "start" => Ok(HorizontalAlign::Start),
        "center" => Ok(HorizontalAlign::Center),
        "end" => Ok(HorizontalAlign::End),
        _ => Err(refused(format!(
            "horizontal has to be \"start\", \"center\" or \"end\", not {name:?}"
        ))),
    }
}

fn language(code: &str) -> PyResult<Lang> {
    let letters = code.as_bytes().try_into().ok();
    letters.and_then(Lang::from_iso).ok_or_else(|| {
        refused(format!(
            "hyphenate has to be None or the two-letter code of a language with known word breaks, \
             such as \"en\", not {code:?}"
        ))
    })
}
