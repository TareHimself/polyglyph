//! Fit and draw text inside any shape.

mod fit;
mod region;
mod shape;

pub use fit::{
    FitError, FitOptions, Glyph, HorizontalAlign, InvalidOutlineWidth, InvalidResolution,
    InvalidSizes, InvalidTolerance, Layout, Line, OutlineWidth, Resolution, SizeHit, SizeRange,
    Tolerance, VerticalAlign, fit,
};
pub use region::{Distance, InvalidDistance, Region, RegionError};
pub use shape::{Font, FontError, Lang};
