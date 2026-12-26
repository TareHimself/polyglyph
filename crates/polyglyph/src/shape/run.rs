use std::ops::Range;

use harfrust::font::metrics::GlyphExtents;
use harfrust::{
    Buffer, ClusterLevel, Direction, Feature, GlyphId, ShapeError, ShapeOptions, ShaperFont,
};

use unicode_bidi::Level;

use super::FontPack;
use super::measure::Measure;

const MISSING_GLYPH: u32 = 0;

/// A shaped word, or a piece of one, as parts in the order they are read.
#[derive(Debug)]
pub(crate) struct Run {
    pub(crate) parts: Vec<RunPart>,
}

/// Letters with one level. x points along the line. All distances are a share of the font size, with y
/// pointing down.
#[derive(Debug, Clone)]
pub(crate) struct RunPart {
    pub(crate) level: Level,
    pub(crate) glyphs: Vec<PlacedGlyph>,
    pub(crate) advance: f32,
    pub(crate) ink: Option<Ink>,
    pub(super) missing: Vec<char>,
}

/// A piece of a word. The letters around it can change how it looks.
pub(super) struct InText<'a> {
    pub(super) text: &'a str,
    pub(super) range: Range<usize>,
}

impl<'a> InText<'a> {
    /// `range` counts from the start of this piece.
    pub(super) fn part(&self, range: &Range<usize>) -> Self {
        Self {
            text: self.text,
            range: self.range.start + range.start..self.range.start + range.end,
        }
    }

    pub(super) fn letters(&self) -> &'a str {
        &self.text[self.range.clone()]
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PlacedGlyph {
    pub(crate) font: usize,
    pub(crate) id: u32,
    pub(crate) x: f32,
    pub(crate) y: f32,
    /// A quarter turn clockwise on the page.
    pub(crate) turned: bool,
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
    /// Measured from the origin of the glyph.
    pub(super) fn of(extents: &GlyphExtents<f32>, em: f32) -> Self {
        Self {
            left: extents.x_bearing / em,
            right: (extents.x_bearing + extents.width) / em,
            top: -extents.y_bearing / em,
            bottom: (extents.height - extents.y_bearing) / em,
        }
    }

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

    pub(super) fn moved_down(self, distance: f32) -> Self {
        Self {
            top: self.top + distance,
            bottom: self.bottom + distance,
            ..self
        }
    }

    pub(crate) fn height(self) -> f32 {
        self.bottom - self.top
    }
}

impl Run {
    pub(crate) fn ink(&self) -> Option<Ink> {
        let inks = self.parts.iter().filter_map(|part| part.ink);
        inks.reduce(Ink::union)
    }

    pub(super) fn missing(&self) -> impl Iterator<Item = char> {
        self.parts
            .iter()
            .flat_map(|part| part.missing.iter().copied())
    }
}

impl RunPart {
    pub(super) fn empty(level: Level) -> Self {
        Self {
            level,
            glyphs: Vec::new(),
            advance: 0.0,
            ink: None,
            missing: Vec::new(),
        }
    }

    pub(crate) fn measure(&self) -> Measure {
        Measure::new(self.advance, self.ink)
    }

    pub(super) fn with_outline(mut self, outline: f32) -> Self {
        self.ink = self.ink.map(|ink| ink.grown(outline));
        self
    }

    pub(super) fn push(&mut self, glyph: PlacedGlyph, ink: Option<Ink>) {
        let inks = self.ink.into_iter().chain(ink);
        self.ink = inks.reduce(Ink::union);
        self.glyphs.push(glyph);
    }

    pub(super) fn add(&mut self, fonts: &FontPack, font: usize, letters: &InText) {
        let face = &fonts.font(font).face;
        let shaped = shape_in(face, letters, direction(self.level));
        let em = f32::from(face.units_per_em());
        self.missing
            .extend(missing_chars(&shaped, letters.letters()));
        for (info, position) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
            let glyph = PlacedGlyph {
                font,
                id: info.glyph_id,
                x: self.advance + font_units(position.x_offset) / em,
                y: -font_units(position.y_offset) / em,
                turned: false,
            };
            let ink = ink_extents(face, info.glyph_id).map(|extents| Ink {
                left: glyph.x + extents.x_bearing / em,
                right: glyph.x + (extents.x_bearing + extents.width) / em,
                top: glyph.y - extents.y_bearing / em,
                bottom: glyph.y + (extents.height - extents.y_bearing) / em,
            });
            self.push(glyph, ink);
            self.advance += font_units(position.x_advance) / em;
        }
    }
}

pub(super) fn direction(level: Level) -> Direction {
    if level.is_rtl() {
        Direction::RightToLeft
    } else {
        Direction::LeftToRight
    }
}

/// Letters that join, as in Arabic, also join the text around them.
pub(super) fn shape_in(face: &harfrust::Font, letters: &InText, direction: Direction) -> Buffer {
    let mut buffer = Buffer::new();
    buffer.set_direction(direction);
    buffer.set_pre_context(&letters.text[..letters.range.start]);
    buffer.set_post_context(&letters.text[letters.range.end..]);
    let shaped = shape(face, letters.letters(), buffer, &[]);
    shaped.expect("the font shaped text when it was loaded")
}

/// The box around the drawn part of a glyph in font units, or `None` when nothing is drawn.
pub(super) fn ink_extents(face: &harfrust::Font, glyph: u32) -> Option<GlyphExtents<f32>> {
    face.glyph_metrics()
        .extents(GlyphId::new(glyph))
        .filter(|extents| extents.width > 0.0 && extents.height > 0.0)
}

/// In the direction that the letters are read in.
pub(super) fn shape_text(face: &harfrust::Font, text: &str) -> Result<Buffer, ShapeError> {
    shape(face, text, Buffer::new(), &[])
}

pub(super) fn shape_with(
    face: &harfrust::Font,
    text: &str,
    direction: Direction,
    features: &[Feature],
) -> Result<Buffer, ShapeError> {
    let mut buffer = Buffer::new();
    buffer.set_direction(direction);
    shape(face, text, buffer, features)
}

fn shape(
    face: &harfrust::Font,
    text: &str,
    mut buffer: Buffer,
    features: &[Feature],
) -> Result<Buffer, ShapeError> {
    buffer.set_cluster_level(ClusterLevel::MonotoneCharacters);
    buffer.push_str(text);
    buffer.guess_segment_properties();
    let options = ShapeOptions::new().features(features);
    harfrust::shape(&ShaperFont::new(face), &mut buffer, options)?;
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
pub(super) fn font_units(value: i32) -> f32 {
    value as f32
}
