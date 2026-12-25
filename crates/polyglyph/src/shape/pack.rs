use std::ops::Range;

use super::Font;
use super::letters::{base, letters};

const MAIN: usize = 0;

/// A main font, and fallback fonts for the letters that it cannot show.
#[derive(Clone)]
pub struct FontPack {
    main: Font,
    fallbacks: Vec<Font>,
}

/// A piece of text that is shaped with one font of the pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Stretch {
    pub(super) font: usize,
    pub(super) range: Range<usize>,
}

impl From<Font> for FontPack {
    fn from(main: Font) -> Self {
        Self::new(main, [])
    }
}

impl FontPack {
    /// The fallbacks are tried in order. A word stays in one font when any font has all its letters.
    ///
    /// A letter that a font has only as an empty glyph comes from the next font that shows it.
    pub fn new(main: Font, fallbacks: impl IntoIterator<Item = Font>) -> Self {
        let fallbacks = fallbacks.into_iter().collect();
        Self { main, fallbacks }
    }

    /// `index` is 0 for the main font, 1 for the first fallback, and so on.
    pub(crate) fn font(&self, index: usize) -> &Font {
        match index.checked_sub(1) {
            None => &self.main,
            Some(fallback) => &self.fallbacks[fallback],
        }
    }

    /// Which font draws which part of `word`, from its start to its end.
    pub(super) fn stretches(&self, word: &str) -> Vec<Stretch> {
        if self.fallbacks.is_empty() || self.main.shows(word) {
            let range = 0..word.len();
            return vec![Stretch { font: MAIN, range }];
        }
        let groups = kept_together(word).into_iter();
        joined(groups.flat_map(|group| self.stretches_of_group(word, group)))
    }

    fn stretches_of_group(&self, word: &str, group: Range<usize>) -> Vec<Stretch> {
        if let Some(font) = self.first_showing(&word[group.clone()]) {
            return vec![Stretch { font, range: group }];
        }
        letters(&word[group.clone()])
            .into_iter()
            .map(|letter| {
                let range = group.start + letter.start..group.start + letter.end;
                let font = self.font_for(&word[range.clone()]);
                Stretch { font, range }
            })
            .collect()
    }

    /// When no font has `letter`, shaping with the font of its base reports only what is missing.
    pub(super) fn font_for(&self, letter: &str) -> usize {
        self.first_showing(letter)
            .or_else(|| self.first(|font| font.has(letter)))
            .or_else(|| {
                let base = base(letter)?.to_string();
                self.first(|font| font.has(&base))
            })
            .unwrap_or(MAIN)
    }

    /// The font of the letter before the hyphen, when it has one.
    pub(super) fn font_for_hyphen_after(&self, before: usize) -> usize {
        if self.font(before).shows("-") {
            before
        } else {
            self.font_for("-")
        }
    }

    fn first_showing(&self, text: &str) -> Option<usize> {
        self.first(|font| font.shows(text))
    }

    fn first(&self, is_right: impl Fn(&Font) -> bool) -> Option<usize> {
        (0..=self.fallbacks.len()).find(|&index| is_right(self.font(index)))
    }
}

/// Neighbors with the same font become one, so that they are shaped together.
pub(super) fn joined(stretches: impl IntoIterator<Item = Stretch>) -> Vec<Stretch> {
    let mut all: Vec<Stretch> = Vec::new();
    for stretch in stretches {
        match all.last_mut() {
            Some(last) if last.font == stretch.font => last.range.end = stretch.range.end,
            _ => all.push(stretch),
        }
    }
    all
}

/// The stretches inside `range`, counted from its start.
pub(super) fn cut(stretches: &[Stretch], range: &Range<usize>) -> Vec<Stretch> {
    let inside = stretches.iter().filter_map(|stretch| {
        let font = stretch.font;
        shared(&stretch.range, range).map(|range| Stretch { font, range })
    });
    inside.collect()
}

/// The part of `text` that is inside `range`, counted from the start of `range`.
pub(super) fn shared(text: &Range<usize>, range: &Range<usize>) -> Option<Range<usize>> {
    let start = text.start.max(range.start);
    let end = text.end.min(range.end);
    (start < end).then(|| start - range.start..end - range.start)
}

/// Letters beside each other share a font. Every symbol, digit and punctuation mark is on its own.
fn kept_together(word: &str) -> Vec<Range<usize>> {
    let mut groups: Vec<Range<usize>> = Vec::new();
    let mut after_letter = false;
    for part in letters(word) {
        let is_letter = base(&word[part.clone()]).is_some_and(char::is_alphabetic);
        match groups.last_mut() {
            Some(group) if is_letter && after_letter => group.end = part.end,
            _ => groups.push(part),
        }
        after_letter = is_letter;
    }
    groups
}
