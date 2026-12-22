use harfrust::GlyphId;
use harfrust::font::glyph::outline::{DrawMemory, DrawOptions, PathElement};

use super::Font;
use super::run::ink_extents;

impl Font {
    /// The curves of a glyph in font units, with y pointing up. `None` when the font has none.
    pub(crate) fn contours(&self, glyph: u32) -> Option<Vec<PathElement>> {
        let outline = self.face.outline_glyphs().get(GlyphId::new(glyph))?;
        let mut contours = Vec::new();
        outline
            .draw(&DrawOptions::new(), DrawMemory::Scratch, &mut contours)
            .ok()?;
        Some(contours)
    }

    pub(crate) fn has_ink(&self, glyph: u32) -> bool {
        ink_extents(&self.face, glyph).is_some()
    }

    pub(crate) fn units_per_em(&self) -> f32 {
        self.face.units_per_em().into()
    }
}
