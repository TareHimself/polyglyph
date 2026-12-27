//! Fit and draw text inside any shape.

#[cfg(feature = "render")]
mod draw;
mod fit;
mod region;
#[cfg(feature = "render")]
mod render;
mod shape;

#[cfg(feature = "render")]
pub use draw::{TextArea, draw};
pub use fit::{
    ColumnAlign, Direction, FitError, FitOptions, Glyph, HorizontalAlign, InvalidOutlineWidth,
    InvalidResolution, InvalidSizes, InvalidTolerance, Layout, Line, OutlineWidth, Resolution,
    SizeHit, SizeRange, Tolerance, VerticalAlign, fit,
};
pub use region::{Distance, InvalidDistance, Region, RegionError};
#[cfg(feature = "render")]
pub use render::{Canvas, CanvasError, Colors, DrawError, Pixels, ThreadPool, ThreadPoolError};
pub use shape::{Font, FontError, FontPack, Lang, hyphenation_language, supports_hyphenation};

#[cfg(all(doctest, feature = "render"))]
#[doc = include_str!("../../../docs/rust.md")]
struct ExampleInTheDocs;
