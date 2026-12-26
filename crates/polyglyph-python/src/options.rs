use polyglyph::{
    ColumnAlign, Direction, Distance, HorizontalAlign, Lang, OutlineWidth, Resolution, SizeRange,
    Tolerance, VerticalAlign, hyphenation_language,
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
            vertical="center", horizontal="center", hyphenate=None,
            direction="left_to_right", column_align=None
        ),
        text_signature = "(*, min_size, max_size, tolerance=2.0, resolution=256, line_gap=0.0, \
            inset=0.0, outline=0.0, vertical='center', horizontal='center', hyphenate=None, \
            direction='left_to_right', column_align=None)"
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
        direction: &str,
        column_align: Option<&str>,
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
            direction: text_direction(direction, column_align)?,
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

fn text_direction(name: &str, align: Option<&str>) -> PyResult<Direction> {
    match (name, align) {
        ("left_to_right", None) => Ok(Direction::LeftToRight),
        ("right_to_left", None) => Ok(Direction::RightToLeft),
        ("left_to_right" | "right_to_left", Some(_)) => {
            Err(refused("column_align is only for direction=\"columns\""))
        }
        ("columns", align) => align
            .map_or(Ok(ColumnAlign::default()), column_align)
            .map(Direction::Columns),
        _ => Err(refused(format!(
            "direction has to be \"left_to_right\", \"right_to_left\" or \"columns\", not {name:?}"
        ))),
    }
}

fn column_align(name: &str) -> PyResult<ColumnAlign> {
    match name {
        "same_height" => Ok(ColumnAlign::SameHeight),
        "separate" => Ok(ColumnAlign::Separate),
        _ => Err(refused(format!(
            "column_align has to be \"same_height\" or \"separate\", not {name:?}"
        ))),
    }
}

/// Whether `FitOptions(hyphenate=code)` works. The code is ISO 639-1: "de", not "de-DE" or "deu".
#[pyfunction]
pub fn supports_hyphenation(code: &str) -> bool {
    polyglyph::supports_hyphenation(code)
}

fn language(code: &str) -> PyResult<Lang> {
    hyphenation_language(code).ok_or_else(|| {
        refused(format!(
            "hyphenate has to be None or the two-letter code of a language with known word breaks, \
             such as \"en\", not {code:?}"
        ))
    })
}
