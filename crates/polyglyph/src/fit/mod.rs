mod fill;
mod options;
mod reach;
mod search;

use std::borrow::Cow;
use std::error::Error;
use std::fmt;

pub use options::{
    ColumnAlign, Direction, FitOptions, HorizontalAlign, InvalidOutlineWidth, InvalidResolution,
    InvalidSizes, InvalidTolerance, OutlineWidth, Resolution, SizeRange, Tolerance, VerticalAlign,
};

use crate::region::Region;
use crate::shape::{FontPack, LineFlow, Words};
use search::Search;

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub size: f32,
    pub size_hit: SizeHit,
    pub lines: Vec<Line>,
}

/// Which end of the size range a layout reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeHit {
    /// It has the largest size, so it could have been bigger.
    Max,
    Between,
    /// Only the smallest size fits. With centered lines, a larger one may fit farther from the middle.
    Min,
}

/// A row of letters, or a column with [`Direction::Columns`].
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// In the order it is read.
    pub text: String,
    /// The letters of the line, from left to right or from top to bottom. Spaces between words have no
    /// glyph here.
    pub glyphs: Vec<Glyph>,
}

/// One glyph of a font, placed by its origin on the baseline. In the units of the region, with
/// y pointing down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glyph {
    /// 0 is the main font, 1 the first fallback, and so on.
    pub font: usize,
    pub id: u32,
    pub x: f32,
    pub y: f32,
    /// The letter lies on its side: a quarter turn clockwise around its origin.
    pub turned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FitError {
    EmptyText,
    RegionTooSmall,
    MissingGlyphs(Vec<char>),
    TooLongAtMinSize,
}

/// Finds the largest font size at which `text` fits in `region`, and places every letter.
///
/// With [`VerticalAlign::Center`], or [`HorizontalAlign::Center`] for columns, it is the largest size
/// that fits close to the middle. If no size does, it is the largest that fits anywhere.
///
/// Sizes are tried from the largest down, each one `tolerance` smaller than the last, and then the
/// smallest. Any white space separates words.
///
/// # Errors
///
/// When there is nothing to draw, no font has a letter, or the text does not fit at any size.
pub fn fit(
    region: &Region,
    text: &str,
    font: &FontPack,
    options: &FitOptions,
) -> Result<Layout, FitError> {
    let outline = options.outline.share_of_size();
    let flow = options.direction.line_flow();
    let words = Words::new(text, font, outline, options.hyphenate, flow);
    let missing = words.missing_glyphs();
    if !missing.is_empty() {
        return Err(FitError::MissingGlyphs(missing));
    }
    let ink = words.ink().ok_or(FitError::EmptyText)?;
    let region = match flow {
        LineFlow::Rows(_) => Cow::Borrowed(region),
        LineFlow::Columns => Cow::Owned(region.turned_left()),
    };
    let scale = region.cell_scale(options.resolution.cells());
    let rows = region.free_rows(&scale, scale.to_cells(options.inset.get()));
    if !rows.has_room_for(ink.height() * scale.to_cells(options.sizes.smallest())) {
        return Err(FitError::RegionTooSmall);
    }
    let search = Search {
        rows: &rows,
        scale,
        words: &words,
        ink,
        line_height: (words.line_height() + 2.0 * outline).max(ink.height()),
        options,
        aligns: options.row_aligns(),
    };
    search.best_layout().ok_or(FitError::TooLongAtMinSize)
}

impl fmt::Display for FitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyText => write!(f, "the text has nothing to draw"),
            Self::RegionTooSmall => {
                write!(
                    f,
                    "the shape has no room for one line at the smallest font size"
                )
            }
            Self::MissingGlyphs(letters) => write!(f, "no font has {letters:?}"),
            Self::TooLongAtMinSize => {
                write!(f, "the text does not fit at the smallest font size")
            }
        }
    }
}

impl Error for FitError {}
