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
    /// The font has no usable curves for this glyph. `font` counts like [`Glyph::font`].
    ///
    /// [`Glyph::font`]: crate::Glyph::font
    UnreadableGlyph {
        font: usize,
        id: u32,
    },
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
            Self::UnreadableGlyph { font: 0, id } => {
                write!(f, "the main font has no usable curves for glyph {id}")
            }
            Self::UnreadableGlyph { font, id } => {
                write!(
                    f,
                    "fallback font {font} has no usable curves for glyph {id}"
                )
            }
        }
    }
}

impl Error for DrawError {}
