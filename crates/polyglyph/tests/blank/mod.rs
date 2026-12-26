use crate::tables::curves_of;

/// The same font with empty glyphs, so that their letters come from a fallback.
pub fn with_blank(font: &'static [u8], glyphs: &[u32]) -> Vec<u8> {
    let mut bytes = font.to_vec();
    for &glyph in glyphs {
        let start = curves_of(font, glyph);
        bytes[start..start + 10].fill(0);
    }
    bytes
}
