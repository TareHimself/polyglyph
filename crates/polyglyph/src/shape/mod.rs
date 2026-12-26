mod breaks;
mod column;
mod contours;
mod coverage;
mod letters;
mod measure;
mod order;
mod pack;
mod posture;
mod run;
mod segments;
mod shaper;
mod words;

use std::error::Error;
use std::fmt;

pub use breaks::{hyphenation_language, supports_hyphenation};
pub use hypher::Lang;
pub(crate) use measure::{Growth, LineMeasure, Measure};
pub(crate) use order::reorder_visual;
pub use pack::FontPack;
pub(crate) use run::{Ink, PlacedGlyph, Run};
pub(crate) use shaper::LineFlow;
pub(crate) use unicode_bidi::Level;
pub(crate) use words::{Part, Position, Words};

/// A font that text can be measured and drawn with.
#[derive(Clone)]
pub struct Font {
    face: harfrust::Font,
    line_height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontError {
    Unreadable,
    NoLineHeight,
}

impl Font {
    /// `index` picks a font inside a collection file. Use 0 for a file with one font.
    ///
    /// # Errors
    ///
    /// When the bytes hold no usable font at `index`, or the font has no line height.
    pub fn from_bytes(bytes: impl Into<Vec<u8>>, index: u32) -> Result<Self, FontError> {
        let face = harfrust::Font::new(bytes.into(), index).ok_or(FontError::Unreadable)?;
        if face.num_glyphs() == 0 || run::shape_text(&face, " ").is_err() {
            return Err(FontError::Unreadable);
        }
        let line = face.metrics().h_line().ok_or(FontError::NoLineHeight)?;
        let units = line.ascender.to_f32() - line.descender.to_f32();
        if units <= 0.0 {
            return Err(FontError::NoLineHeight);
        }
        let line_height = units / f32::from(face.units_per_em());
        Ok(Self { face, line_height })
    }

    pub(crate) fn has_ink(&self, glyph: u32) -> bool {
        run::ink_extents(&self.face, glyph).is_some()
    }

    /// From the top of one line to the top of the next, as a share of the font size.
    pub(crate) fn line_height(&self) -> f32 {
        self.line_height
    }
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable => write!(f, "the bytes do not hold a usable font at this index"),
            Self::NoLineHeight => write!(f, "the font does not say how tall a line is"),
        }
    }
}

impl Error for FontError {}
