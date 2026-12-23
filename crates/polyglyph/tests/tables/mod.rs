//! Where a TrueType font keeps the curves of a letter, for tests that change the bytes of a font.

/// The start of the glyph: 2 bytes for its contours, 8 for its box, and then the contour ends.
pub fn curves_of(font: &'static [u8], letter: char) -> usize {
    let index = usize::try_from(glyph_id(font, letter)).unwrap();
    let has_short_offsets = short(font, table(font, b"head") + 50) == 0;
    let offset = if has_short_offsets {
        2 * usize::from(short(font, table(font, b"loca") + 2 * index))
    } else {
        long(font, table(font, b"loca") + 4 * index)
    };
    table(font, b"glyf") + offset
}

pub fn glyph_id(font: &'static [u8], letter: char) -> u32 {
    let face = harfrust::Font::new(font, 0).unwrap();
    face.charmap().map_unicode(letter).unwrap().to_u32()
}

fn table(font: &[u8], tag: &[u8]) -> usize {
    let mut records = font[12..].chunks(16);
    let record = records.position(|record| record.starts_with(tag)).unwrap();
    long(font, 12 + 16 * record + 8)
}

fn short(font: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([font[at], font[at + 1]])
}

fn long(font: &[u8], at: usize) -> usize {
    (usize::from(short(font, at)) << 16) + usize::from(short(font, at + 2))
}
