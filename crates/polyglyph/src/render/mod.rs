mod band;
mod blend;
mod canvas;
mod drawing;
mod glyphs;
mod pool;

use std::error::Error;
use std::fmt;

pub(crate) use canvas::CanvasSize;
pub use canvas::{Canvas, CanvasError, Colors, Pixels};
pub(crate) use drawing::Drawing;
pub use pool::{ThreadPool, ThreadPoolError};

use crate::fit::FitError;

/// Why a text was not drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawError {
    Fit(FitError),
    /// Part of the text or its outline would be outside the canvas.
    OutsideCanvas,
    /// The font has no usable curves for this glyph.
    UnreadableGlyph(u32),
}

impl From<FitError> for DrawError {
    fn from(error: FitError) -> Self {
        Self::Fit(error)
    }
}

impl fmt::Display for DrawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fit(error) => error.fmt(f),
            Self::OutsideCanvas => write!(f, "the text is not completely inside the canvas"),
            Self::UnreadableGlyph(id) => write!(f, "the font has no usable curves for glyph {id}"),
        }
    }
}

impl Error for DrawError {}
