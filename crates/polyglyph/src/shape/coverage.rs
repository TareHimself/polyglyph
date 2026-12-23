use std::ops::Range;

use super::Font;
use super::letters::letters;
use super::run::{missing_chars, shape_text};

impl Font {
    /// Whether every letter of `text` has a glyph, even one that cannot be drawn.
    pub(super) fn has(&self, text: &str) -> bool {
        shape_text(&self.face, text).is_ok_and(|shaped| missing_chars(&shaped, text).is_empty())
    }

    /// Whether every letter of `text` can be seen when it is drawn.
    pub(super) fn shows(&self, text: &str) -> bool {
        let letters = letters(text);
        self.shows_single_chars(text, &letters) || self.shows_when_shaped(text, &letters)
    }

    /// Much faster than shaping, but it says no to letters of several characters.
    fn shows_single_chars(&self, text: &str, letters: &[Range<usize>]) -> bool {
        let charmap = self.face.charmap();
        let is_drawn = |char| {
            let glyph = charmap.map_unicode(char);
            glyph.is_some_and(|glyph| self.can_draw(glyph.to_u32()))
        };
        letters.len() == text.chars().count() && text.chars().all(is_drawn)
    }

    fn shows_when_shaped(&self, text: &str, letters: &[Range<usize>]) -> bool {
        let Ok(shaped) = shape_text(&self.face, text) else {
            return false;
        };
        if !missing_chars(&shaped, text).is_empty() {
            return false;
        }
        let glyphs = shaped.glyph_infos().iter();
        let mut glyphs: Vec<(usize, u32)> = glyphs
            .map(|info| (info.cluster as usize, info.glyph_id))
            .collect();
        glyphs.sort_unstable();
        letters.iter().all(|letter| {
            glyphs.iter().enumerate().any(|(index, &(start, glyph))| {
                let later = glyphs[index..].iter().map(|&(at, _)| at);
                let end = later.into_iter().find(|&at| at > start);
                start < letter.end
                    && end.unwrap_or(text.len()) > letter.start
                    && self.can_draw(glyph)
            })
        })
    }

    fn can_draw(&self, glyph: u32) -> bool {
        self.has_ink(glyph)
            && self
                .contours(glyph)
                .is_some_and(|contours| !contours.is_empty())
    }
}
