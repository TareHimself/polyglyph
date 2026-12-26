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
        let place = |x: f32, y: f32| {
            if glyph.turned {
                (left + y * scale, baseline + x * scale)
            } else {
                (left + x * scale, baseline - y * scale)
            }
        };
        let mut path = PathBuilder::new();
        for contour in contours {
            match *contour {
                PathElement::MoveTo { x, y } => {
                    let to = place(x, y);
                    path.move_to(to.0, to.1);
                }
                PathElement::LineTo { x, y } => {
                    let to = place(x, y);
                    path.line_to(to.0, to.1);
                }
                PathElement::QuadTo { cx0, cy0, x, y } => {
                    let (curve, to) = (place(cx0, cy0), place(x, y));
                    path.quad_to(curve.0, curve.1, to.0, to.1);
                }
                PathElement::CurveTo {
                    cx0,
                    cy0,
                    cx1,
                    cy1,
                    x,
                    y,
                } => {
                    let (first, second, to) = (place(cx0, cy0), place(cx1, cy1), place(x, y));
                    path.cubic_to(first.0, first.1, second.0, second.1, to.0, to.1);
                }
                PathElement::Close => path.close(),
            }
        }
        path.finish()
    }
}
