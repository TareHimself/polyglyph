use harfrust::font::metrics::GlyphExtents;
use harfrust::{Buffer, ClusterLevel, GlyphId, ShapeError, ShapeOptions, ShaperFont};

use super::FontPack;
use super::pack::Stretch;

const MISSING_GLYPH: u32 = 0;

/// A shaped piece of text. All distances are a share of the font size, with y pointing down.
#[derive(Debug)]
pub(crate) struct Run {
    pub(crate) glyphs: Vec<PlacedGlyph>,
    pub(crate) advance: f32,
    pub(crate) ink: Option<Ink>,
    missing: Vec<char>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PlacedGlyph {
    pub(crate) font: usize,
    pub(crate) id: u32,
    pub(crate) x: f32,
    pub(crate) y: f32,
}

/// The box around the drawn part of the letters and their outline, measured from the start of the baseline.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ink {
    pub(crate) left: f32,
    pub(crate) right: f32,
    pub(crate) top: f32,
    pub(crate) bottom: f32,
}

impl Ink {
    pub(crate) fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            right: self.right.max(other.right),
            top: self.top.min(other.top),
            bottom: self.bottom.max(other.bottom),
        }
    }

    fn grown(self, outline: f32) -> Self {
        Self {
            left: self.left - outline,
            right: self.right + outline,
            top: self.top - outline,
            bottom: self.bottom + outline,
        }
    }

    pub(crate) fn moved_right(self, distance: f32) -> Self {
        Self {
            left: self.left + distance,
            right: self.right + distance,
            ..self
        }
    }

    pub(crate) fn height(self) -> f32 {
        self.bottom - self.top
    }
}

impl Run {
    pub(super) fn new(fonts: &FontPack, text: &str, stretches: &[Stretch], outline: f32) -> Self {
        let mut run = Self {
            glyphs: Vec::with_capacity(text.len()),
            advance: 0.0,
            ink: None,
            missing: Vec::new(),
        };
        for stretch in stretches {
            run.add(fonts, stretch.font, &text[stretch.range.clone()]);
        }
        run.ink = run.ink.map(|ink| ink.grown(outline));
        run
    }

    fn add(&mut self, fonts: &FontPack, font: usize, text: &str) {
        let face = &fonts.font(font).face;
        let shaped = shape_text(face, text).expect("the font shaped text when it was loaded");
        let em = f32::from(face.units_per_em());
        self.missing.extend(missing_chars(&shaped, text));
        for (info, position) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
            let glyph = PlacedGlyph {
                font,
                id: info.glyph_id,
                x: self.advance + font_units(position.x_offset) / em,
                y: -font_units(position.y_offset) / em,
            };
            let ink = ink_extents(face, info.glyph_id).map(|extents| Ink {
                left: glyph.x + extents.x_bearing / em,
                right: glyph.x + (extents.x_bearing + extents.width) / em,
                top: glyph.y - extents.y_bearing / em,
                bottom: glyph.y + (extents.height - extents.y_bearing) / em,
            });
            self.ink = self.ink.into_iter().chain(ink).reduce(Ink::union);
            self.advance += font_units(position.x_advance) / em;
            self.glyphs.push(glyph);
        }
    }

    pub(super) fn missing(&self) -> &[char] {
        &self.missing
    }
}

/// The box around the drawn part of a glyph in font units, or `None` when nothing is drawn.
pub(super) fn ink_extents(face: &harfrust::Font, glyph: u32) -> Option<GlyphExtents<f32>> {
    face.glyph_metrics()
        .extents(GlyphId::new(glyph))
        .filter(|extents| extents.width > 0.0 && extents.height > 0.0)
}

pub(super) fn shape_text(face: &harfrust::Font, text: &str) -> Result<Buffer, ShapeError> {
    let mut buffer = Buffer::new();
    buffer.set_cluster_level(ClusterLevel::MonotoneCharacters);
    buffer.push_str(text);
    buffer.guess_segment_properties();
    harfrust::shape(&ShaperFont::new(face), &mut buffer, ShapeOptions::new())?;
    Ok(buffer)
}

pub(super) fn missing_chars(shaped: &Buffer, text: &str) -> Vec<char> {
    text.char_indices()
        .filter(|&(at, _)| {
            shaped
                .glyph_infos()
                .iter()
                .any(|info| info.glyph_id == MISSING_GLYPH && info.cluster as usize == at)
        })
        .map(|(_, letter)| letter)
        .collect()
}

#[expect(
    clippy::cast_precision_loss,
    reason = "font units in one word are far below 2^24, where f32 is still exact"
)]
fn font_units(value: i32) -> f32 {
    value as f32
}
