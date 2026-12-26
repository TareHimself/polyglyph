mod cells;
mod clearance;
mod distance;
mod grid;
mod outline;
mod raster;
mod rows;
mod scale;

use std::error::Error;
use std::fmt;

pub(crate) use cells::{ROUNDING, cell_index, cells_covering, cells_within, coordinate};
pub use distance::{Distance, InvalidDistance};
use outline::Outline;
pub(crate) use rows::{FreeRows, Span};
pub(crate) use scale::CellScale;

/// The shape that text has to stay inside.
#[derive(Debug, Clone)]
pub struct Region {
    outline: Outline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegionError {
    WrongPixelCount {
        expected: usize,
        actual: usize,
    },
    TooFewPoints,
    /// Coordinates run from -1,000,000,000 to 1,000,000,000. The longest side is at most 1,000,000,000.
    PointOutOfRange,
    /// Nothing is inside the shape, or its longest side is below 0.000001.
    Empty,
}

impl Region {
    /// Reads one byte per pixel, row by row: 0 is outside, anything else is inside.
    ///
    /// # Errors
    ///
    /// When the number of pixels is not `width * height`, or no pixel is inside.
    pub fn from_mask(width: usize, height: usize, pixels: &[u8]) -> Result<Self, RegionError> {
        let expected = width.saturating_mul(height);
        if pixels.len() != expected {
            return Err(RegionError::WrongPixelCount {
                expected,
                actual: pixels.len(),
            });
        }
        let outline = Outline::of_mask(width, pixels)?;
        Ok(Self { outline })
    }

    /// Takes the corners of the shape in order. The last corner joins the first.
    ///
    /// # Errors
    ///
    /// When there are fewer than three points, a point is out of range, or nothing is inside.
    pub fn from_polygon(points: &[(f32, f32)]) -> Result<Self, RegionError> {
        let outline = Outline::of_polygon(points)?;
        Ok(Self { outline })
    }

    /// The shape after a quarter turn to the left, so that its right side is on top: (x, y) becomes (y, -x).
    pub(crate) fn turned_left(&self) -> Self {
        Self {
            outline: self.outline.turned_left(),
        }
    }

    /// How the shape is scaled when its longest side is split into `resolution` cells.
    pub(crate) fn cell_scale(&self, resolution: f32) -> CellScale {
        self.outline.cell_scale(resolution)
    }

    /// The part of each row of cells that text may use. `inset` is in cells.
    pub(crate) fn free_rows(&self, scale: &CellScale, inset: f32) -> FreeRows {
        let edges = self.outline.edges_in_cells(scale);
        let inside = raster::rasterize(&edges, self.outline.far_corner_in_cells(scale));
        FreeRows::new(&clearance::keep_inset(&inside, inset))
    }
}

impl fmt::Display for RegionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongPixelCount { expected, actual } => {
                write!(f, "the mask needs {expected} pixels but has {actual}")
            }
            Self::TooFewPoints => write!(f, "a polygon needs at least three points"),
            Self::PointOutOfRange => {
                write!(
                    f,
                    "polygon points must be within 1000000000 of 0 and of each other"
                )
            }
            Self::Empty => write!(f, "nothing is inside the shape"),
        }
    }
}

impl Error for RegionError {}
