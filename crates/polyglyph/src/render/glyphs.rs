use harfrust::font::glyph::outline::PathElement;
use tiny_skia::{Path, PathBuilder};

use super::DrawError;
use crate::fit::{Glyph, Layout};
use crate::shape::{Font, FontPack};

/// Places the glyphs of a layout in pixels from `origin`.
pub(super) struct Placement<'a> {
    pub(super) layout: &'a Layout,
    pub(super) font: &'a FontPack,
    pub(super) origin: (f32, f32),
}

impl Placement<'_> {
    pub(super) fn letters(&self) -> Result<Vec<Path>, DrawError> {
        let glyphs = self.layout.lines.iter().flat_map(|line| &line.glyphs);
        glyphs
            .filter_map(|glyph| self.letter(glyph).transpose())
            .collect()
    }

    /// `None` for a glyph that draws nothing.
    fn letter(&self, glyph: &Glyph) -> Result<Option<Path>, DrawError> {
        let font = self.font.font(glyph.font);
        let contours = font.contours(glyph.id);
        let letter = contours.and_then(|contours| self.path(glyph, font, &contours));
        if letter.is_none() && font.has_ink(glyph.id) {
            return Err(DrawError::UnreadableGlyph {
                font: glyph.font,
                id: glyph.id,
            });
        }
        Ok(letter)
    }

    fn path(&self, glyph: &Glyph, font: &Font, contours: &[PathElement]) -> Option<Path> {
        let scale = self.layout.size / font.units_per_em();
        let (left, baseline) = (glyph.x - self.origin.0, glyph.y - self.origin.1);
        let x = |units: f32| left + units * scale;
        let y = |units: f32| baseline - units * scale;
        let mut path = PathBuilder::new();
        for contour in contours {
            match *contour {
                PathElement::MoveTo { x: x0, y: y0 } => path.move_to(x(x0), y(y0)),
                PathElement::LineTo { x: x0, y: y0 } => path.line_to(x(x0), y(y0)),
                PathElement::QuadTo {
                    cx0,
                    cy0,
                    x: x0,
                    y: y0,
                } => path.quad_to(x(cx0), y(cy0), x(x0), y(y0)),
                PathElement::CurveTo {
                    cx0,
                    cy0,
                    cx1,
                    cy1,
                    x: x0,
                    y: y0,
                } => path.cubic_to(x(cx0), y(cy0), x(cx1), y(cy1), x(x0), y(y0)),
                PathElement::Close => path.close(),
            }
        }
        path.finish()
    }
}
