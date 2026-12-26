use std::error::Error;
use std::fmt;

use super::SizeHit;
use crate::region::Distance;
use crate::shape::{Lang, Level, LineFlow};

const SMALLEST_SIZE: f32 = 0.000_001;
const LARGEST_SIZE: f32 = 1_000_000_000.0;
const LOWEST_PERCENT: f32 = 0.1;
const HIGHEST_PERCENT: f32 = 50.0;
const FEWEST_CELLS: u16 = 64;
const MOST_CELLS: u16 = 4096;

/// Where the lines go, or where the letters of a column go. No line is broken early to move the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerticalAlign {
    Top,
    /// Lines go around the height that has half the area of the region above it. A size is only used when
    /// the middle of the text is at most half the font size away from there, unless no size fits so close.
    Center,
    Bottom,
}

/// Where the letters of a line go, or where the columns go. Reading starts at the start: the left side
/// with [`Direction::LeftToRight`], and the right side with the other directions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HorizontalAlign {
    Start,
    /// Columns go around the middle of the area of the region, in the same way as lines with
    /// [`VerticalAlign::Center`].
    Center,
    End,
}

/// Which way the text runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Direction {
    /// In lines from left to right, with the first line at the top. Arabic and Hebrew words inside the text
    /// are read from right to left.
    #[default]
    LeftToRight,
    /// In lines from right to left, as in Arabic and Hebrew. English words and numbers inside the text are
    /// read from left to right.
    RightToLeft,
    /// In columns from top to bottom, with the first column at the right, as in Japanese and Chinese.
    ///
    /// English words are turned, and short numbers stand upright. A column is as wide as the font size,
    /// or as the widest letter if that is more.
    Columns(ColumnAlign),
}

/// How columns are placed beside each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColumnAlign {
    /// All columns start at the same height, and [`VerticalAlign`] moves them together.
    #[default]
    SameHeight,
    /// [`VerticalAlign`] places each column on its own. The text can be larger in a round shape.
    Separate,
}

/// Sizes and distances are in the units of the region: pixels for a mask.
#[derive(Debug, Clone, Copy)]
pub struct FitOptions {
    pub sizes: SizeRange,
    pub tolerance: Tolerance,
    pub resolution: Resolution,
    /// Extra space between lines, on top of the line height of the tallest font in the text, or between
    /// columns. The sum is rounded up to whole cells of the grid that `resolution` sets.
    pub line_gap: Distance,
    /// Free space to keep along the edge of the region.
    pub inset: Distance,
    /// The outline that will be drawn around the letters. It stays inside the inset, and lines move
    /// apart by twice its width.
    pub outline: OutlineWidth,
    pub vertical: VerticalAlign,
    pub horizontal: HorizontalAlign,
    /// The language that decides where words may split. `None` never splits a word.
    /// [`hyphenation_language`](crate::hyphenation_language) gives it for an ISO 639-1 code such as `"de"`.
    pub hyphenate: Option<Lang>,
    pub direction: Direction,
}

/// Where the lines go in a shape that is turned so that they are rows.
#[derive(Debug, Clone, Copy)]
pub(super) struct RowAligns {
    pub(super) of_rows: VerticalAlign,
    pub(super) in_row: HorizontalAlign,
}

/// The smallest and largest font size to try.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SizeRange {
    smallest: f32,
    largest: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InvalidSizes {
    pub smallest: f32,
    pub largest: f32,
}

/// How much smaller each font size tried is than the one before. 2 percent by default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tolerance {
    percent: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InvalidTolerance(pub f32);

/// How far an outline reaches out from each side of a letter, as a share of the font size.
///
/// No outline by default.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OutlineWidth {
    percent: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InvalidOutlineWidth(pub f32);

/// How many cells the longest side of the region is split into. 256 by default.
///
/// More cells follow the edge more closely and take longer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resolution {
    cells: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidResolution(pub u16);

impl Direction {
    pub(super) fn line_flow(self) -> LineFlow {
        match self {
            Self::LeftToRight => LineFlow::Rows(Level::ltr()),
            Self::RightToLeft => LineFlow::Rows(Level::rtl()),
            Self::Columns(_) => LineFlow::Columns,
        }
    }
}

impl FitOptions {
    /// The region is turned a quarter to the left for columns, so its right side becomes the top.
    pub(super) fn row_aligns(&self) -> RowAligns {
        match self.direction {
            Direction::LeftToRight => RowAligns {
                of_rows: self.vertical,
                in_row: self.horizontal,
            },
            Direction::RightToLeft => RowAligns {
                of_rows: self.vertical,
                in_row: match self.horizontal {
                    HorizontalAlign::Start => HorizontalAlign::End,
                    HorizontalAlign::Center => HorizontalAlign::Center,
                    HorizontalAlign::End => HorizontalAlign::Start,
                },
            },
            Direction::Columns(_) => RowAligns {
                of_rows: match self.horizontal {
                    HorizontalAlign::Start => VerticalAlign::Top,
                    HorizontalAlign::Center => VerticalAlign::Center,
                    HorizontalAlign::End => VerticalAlign::Bottom,
                },
                in_row: match self.vertical {
                    VerticalAlign::Top => HorizontalAlign::Start,
                    VerticalAlign::Center => HorizontalAlign::Center,
                    VerticalAlign::Bottom => HorizontalAlign::End,
                },
            },
        }
    }
}

impl SizeRange {
    /// # Errors
    ///
    /// When a size is not between 0.000001 and 1,000,000,000, or `smallest` is above `largest`.
    pub fn new(smallest: f32, largest: f32) -> Result<Self, InvalidSizes> {
        if SMALLEST_SIZE <= smallest && smallest <= largest && largest <= LARGEST_SIZE {
            Ok(Self { smallest, largest })
        } else {
            Err(InvalidSizes { smallest, largest })
        }
    }

    pub(super) fn smallest(self) -> f32 {
        self.smallest
    }

    /// The sizes to try, largest first.
    pub(super) fn descending(self, tolerance: Tolerance) -> impl Iterator<Item = (f32, SizeHit)> {
        let ratio = 1.0 - tolerance.percent / 100.0;
        let between =
            std::iter::successors(Some(self.largest * ratio), move |size| Some(size * ratio))
                .take_while(move |&size| size > self.smallest)
                .map(|size| (size, SizeHit::Between));
        let smallest = (self.smallest < self.largest).then_some((self.smallest, SizeHit::Min));
        [(self.largest, SizeHit::Max)]
            .into_iter()
            .chain(between)
            .chain(smallest)
    }
}

impl Tolerance {
    /// # Errors
    ///
    /// When `percent` is not between 0.1 and 50.
    pub fn percent(percent: f32) -> Result<Self, InvalidTolerance> {
        if (LOWEST_PERCENT..=HIGHEST_PERCENT).contains(&percent) {
            Ok(Self { percent })
        } else {
            Err(InvalidTolerance(percent))
        }
    }
}

impl Default for Tolerance {
    fn default() -> Self {
        Self { percent: 2.0 }
    }
}

impl OutlineWidth {
    /// # Errors
    ///
    /// When `percent` is not between 0 and 100.
    pub fn percent(percent: f32) -> Result<Self, InvalidOutlineWidth> {
        if (0.0..=100.0).contains(&percent) {
            Ok(Self { percent })
        } else {
            Err(InvalidOutlineWidth(percent))
        }
    }

    pub(crate) fn share_of_size(self) -> f32 {
        self.percent / 100.0
    }
}

impl Resolution {
    /// # Errors
    ///
    /// When `cells` is not between 64 and 4096.
    pub fn new(cells: u16) -> Result<Self, InvalidResolution> {
        if (FEWEST_CELLS..=MOST_CELLS).contains(&cells) {
            Ok(Self { cells })
        } else {
            Err(InvalidResolution(cells))
        }
    }

    pub(super) fn cells(self) -> f32 {
        self.cells.into()
    }
}

impl Default for Resolution {
    fn default() -> Self {
        Self { cells: 256 }
    }
}

impl fmt::Display for InvalidSizes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} to {} is not a range of font sizes from {SMALLEST_SIZE} to {LARGEST_SIZE}",
            self.smallest, self.largest
        )
    }
}

impl Error for InvalidSizes {}

impl fmt::Display for InvalidTolerance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a tolerance of {} percent is not from {LOWEST_PERCENT} to {HIGHEST_PERCENT}",
            self.0
        )
    }
}

impl Error for InvalidTolerance {}

impl fmt::Display for InvalidOutlineWidth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "an outline of {} percent is not from 0 to 100", self.0)
    }
}

impl Error for InvalidOutlineWidth {}

impl fmt::Display for InvalidResolution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a resolution of {} cells is not from {FEWEST_CELLS} to {MOST_CELLS}",
            self.0
        )
    }
}

impl Error for InvalidResolution {}
