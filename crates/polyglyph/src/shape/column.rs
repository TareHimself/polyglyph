use harfrust::{Buffer, Direction, Feature, GlyphInfo, Tag};
use read_fonts::TableProvider;

use super::letters::letters;
use super::pack::{Stretch, cut};
use super::posture::{Piece, Posture};
use super::run::{
    InText, Ink, PlacedGlyph, RunPart, direction, font_units, ink_extents, missing_chars, shape_in,
    shape_with,
};
use super::{Font, FontPack, Level};

const VERTICAL_FORMS: Feature = Feature {
    tag: Tag::new(b"vert"),
    value: 1,
    start: Feature::GLOBAL_START,
    end: Feature::GLOBAL_END,
};
const CORNER_MARKS: &str = "、。，．";
const SMALL_KANA: &str =
    "ぁぃぅぇぉっゃゅょゎゕゖァィゥェォッャュョヮヵヶㇰㇱㇲㇳㇴㇵㇶㇷㇸㇹㇺㇻㇼㇽㇾㇿ";
const CELL: f32 = 1.0;
const HALF_CELL: f32 = CELL / 2.0;

/// A run that goes down the page. Its x points down the page and its y points to the left, so a column
/// is a row of a page that is turned a quarter to the left.
///
/// The middle of the column is at y = 0, and every upright letter has a cell as long as the font size.
pub(super) struct ColumnPart<'a> {
    fonts: &'a FontPack,
    part: RunPart,
}

/// How a font sets letters in a column. All distances are a share of the font size.
struct ColumnFont<'a> {
    font: &'a Font,
    index: usize,
    em: f32,
    /// From the baseline up to the middle of the letters.
    middle: f32,
    has_vertical_metrics: bool,
}

/// The place of a letter in a cell that has its middle at 0, 0, with x to the right and y down.
#[derive(Clone, Copy)]
struct InCell {
    x: f32,
    y: f32,
}

impl<'a> ColumnPart<'a> {
    /// `pieces` come from the whole word, so a part of a word looks as it does in the word.
    pub(super) fn shaped(
        fonts: &'a FontPack,
        letters: &InText,
        stretches: &[Stretch],
        pieces: &[Piece],
        level: Level,
    ) -> RunPart {
        let part = RunPart::empty(level);
        let mut column = Self { fonts, part };
        for Piece { posture, range } in pieces {
            column.add_piece(*posture, &letters.part(range), &cut(stretches, range));
        }
        column.finish()
    }

    fn add_piece(&mut self, posture: Posture, piece: &InText, stretches: &[Stretch]) {
        if posture == Posture::SideBySide
            && let Some((font, narrow)) = narrow_pair(self.fonts, piece.letters(), stretches)
        {
            self.add_cell(&ColumnFont::new(self.fonts, font), &narrow);
            return;
        }
        for stretch in stretches {
            let font = ColumnFont::new(self.fonts, stretch.font);
            let piece = piece.part(&stretch.range);
            let text = piece.letters();
            match posture {
                Posture::Upright | Posture::SideBySide => self.add_upright(&font, text),
                Posture::Turned => self.add_turned(&font, &piece),
                Posture::VerticalForm => self.add_vertical_form(&font, &piece),
            }
        }
    }

    /// Starts the run at the cell of its first letter, so that a flat letter such as 一 keeps its place
    /// at the top of a column.
    fn finish(mut self) -> RunPart {
        if let Some(ink) = &mut self.part.ink {
            ink.left = ink.left.min(0.0);
        }
        self.part
    }

    fn add_vertical_form(&mut self, font: &ColumnFont, piece: &InText) {
        let text = piece.letters();
        for at in letters(text) {
            let letter = &text[at.clone()];
            if font.has_vertical_form(letter) {
                self.add_upright(font, letter);
            } else {
                self.add_turned(font, &piece.part(&at));
            }
        }
    }

    fn add_upright(&mut self, font: &ColumnFont, text: &str) {
        if font.has_vertical_metrics {
            self.add_down(font, text);
        } else {
            for at in letters(text) {
                self.add_cell(font, &text[at]);
            }
        }
    }

    /// Places letters where the font says.
    fn add_down(&mut self, font: &ColumnFont, text: &str) {
        let shaped = font.shaped(text, Direction::TopToBottom);
        self.part.missing.extend(missing_chars(&shaped, text));
        for (info, position) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
            let place = InCell {
                x: font_units(position.x_offset) / font.em,
                y: -font_units(position.y_offset) / font.em - HALF_CELL,
            };
            self.push_upright(font, info, text, place);
            self.part.advance -= font_units(position.y_advance) / font.em;
        }
    }

    /// Puts `text` in the middle of one cell.
    fn add_cell(&mut self, font: &ColumnFont, text: &str) {
        let shaped = font.shaped_for_cell(text);
        self.part.missing.extend(missing_chars(&shaped, text));
        let advances = shaped.glyph_positions().iter().map(|at| at.x_advance);
        let mut pen = -font_units(advances.sum()) / font.em / 2.0;
        for (info, position) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
            let place = InCell {
                x: pen + font_units(position.x_offset) / font.em,
                y: font.middle - font_units(position.y_offset) / font.em,
            };
            self.push_upright(font, info, text, place);
            pen += font_units(position.x_advance) / font.em;
        }
        self.part.advance += CELL;
    }

    fn add_turned(&mut self, font: &ColumnFont, piece: &InText) {
        let shaped = shape_in(&font.font.face, piece, direction(self.part.level));
        let missing = missing_chars(&shaped, piece.letters());
        self.part.missing.extend(missing);
        for (info, position) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
            let x = self.part.advance + font_units(position.x_offset) / font.em;
            let y = font.middle - font_units(position.y_offset) / font.em;
            let ink = font.ink(info.glyph_id);
            let ink = ink.map(|ink| ink.moved_right(x).moved_down(y));
            self.push(font, info.glyph_id, (x, y), true, ink);
            self.part.advance += font_units(position.x_advance) / font.em;
        }
    }

    /// `place` is in the cell that starts at the end of the run.
    fn push_upright(&mut self, font: &ColumnFont, info: &GlyphInfo, text: &str, place: InCell) {
        let id = info.glyph_id;
        let letter = text[info.cluster as usize..].chars().next();
        let place = letter.map_or(place, |letter| font.moved_in_cell(letter, id, place));
        let x = self.part.advance + HALF_CELL + place.y;
        let y = -place.x;
        let ink = font.ink(id).map(|ink| Ink {
            left: x + ink.top,
            right: x + ink.bottom,
            top: y - ink.right,
            bottom: y - ink.left,
        });
        self.push(font, id, (x, y), false, ink);
    }

    fn push(&mut self, font: &ColumnFont, id: u32, at: (f32, f32), turned: bool, ink: Option<Ink>) {
        let glyph = PlacedGlyph {
            font: font.index,
            id,
            x: at.0,
            y: at.1,
            turned,
        };
        self.part.push(glyph, ink);
    }
}

impl<'a> ColumnFont<'a> {
    fn new(fonts: &'a FontPack, index: usize) -> Self {
        let font = fonts.font(index);
        let em = f32::from(font.face.units_per_em());
        let line = font.face.metrics().h_line();
        let line = line.expect("the font had a line height when it was loaded");
        let vertical_metrics = font.face.tables().vmtx();
        Self {
            font,
            index,
            em,
            middle: f32::midpoint(line.ascender.to_f32(), line.descender.to_f32()) / em,
            has_vertical_metrics: vertical_metrics.is_ok_and(|table| !table.v_metrics().is_empty()),
        }
    }

    fn shaped(&self, text: &str, direction: Direction) -> Buffer {
        let shaped = shape_with(&self.font.face, text, direction, &[]);
        shaped.expect("the font shaped text when it was loaded")
    }

    /// In a row, but with the vertical forms of the font.
    fn shaped_for_cell(&self, text: &str) -> Buffer {
        let shaped = shape_with(
            &self.font.face,
            text,
            Direction::LeftToRight,
            &[VERTICAL_FORMS],
        );
        shaped.expect("the font shaped text when it was loaded")
    }

    /// Puts a mark or a small letter where a vertical form would have it, when the font has none.
    fn moved_in_cell(&self, letter: char, glyph: u32, place: InCell) -> InCell {
        let is_mark = CORNER_MARKS.contains(letter);
        if !(is_mark || SMALL_KANA.contains(letter))
            || self.has_vertical_form(letter.encode_utf8(&mut [0; 4]))
        {
            return place;
        }
        let Some(ink) = self.ink(glyph) else {
            return place;
        };
        let x = place.x + f32::midpoint(ink.left, ink.right);
        let y = place.y + f32::midpoint(ink.top, ink.bottom);
        if is_mark {
            InCell {
                x: place.x - 2.0 * x,
                y: place.y - 2.0 * y,
            }
        } else {
            InCell {
                x: place.x + y,
                y: place.y - y,
            }
        }
    }

    fn has_vertical_form(&self, letter: &str) -> bool {
        let upright = if self.has_vertical_metrics {
            self.shaped(letter, Direction::TopToBottom)
        } else {
            self.shaped_for_cell(letter)
        };
        let in_row = self.shaped(letter, Direction::LeftToRight);
        let glyphs = |shaped: &Buffer| -> Vec<u32> {
            let infos = shaped.glyph_infos().iter();
            infos.map(|info| info.glyph_id).collect()
        };
        glyphs(&upright) != glyphs(&in_row)
    }

    /// Measured from the origin of the glyph, with y pointing down.
    fn ink(&self, glyph: u32) -> Option<Ink> {
        ink_extents(&self.font.face, glyph).map(|extents| Ink::of(&extents, self.em))
    }
}

/// `pair` in narrow letters, and the first of its fonts that shows them. `None` when no font does, or a
/// letter is missing.
fn narrow_pair(fonts: &FontPack, pair: &str, stretches: &[Stretch]) -> Option<(usize, String)> {
    let narrow = pair.replace('！', "!").replace('？', "?");
    let has_all = stretches
        .iter()
        .all(|stretch| fonts.font(stretch.font).has(&pair[stretch.range.clone()]));
    let mut used = stretches.iter().map(|stretch| stretch.font);
    let font = used.find(|&font| fonts.font(font).shows(&narrow))?;
    has_all.then_some((font, narrow))
}
