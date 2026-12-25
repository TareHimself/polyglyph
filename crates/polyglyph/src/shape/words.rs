use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use hypher::Lang;

use super::breaks::break_points;
use super::pack::{Stretch, joined};
use super::segments::segments;
use super::{FontPack, Ink, Run};

/// The words of a text, with every word and piece measured at most once.
///
/// Text without spaces counts as several words where a line can break without a hyphen.
pub(crate) struct Words<'a> {
    fonts: &'a FontPack,
    outline: f32,
    all: Vec<Word<'a>>,
    space: Run,
    pieces: RefCell<HashMap<(Part, Ending), Rc<Run>>>,
}

/// How a piece is written when its word goes on after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Ending {
    Hyphen,
    Open,
}

struct Word<'a> {
    text: &'a str,
    space_before: bool,
    /// Where a part may start or end: the start of the word, its break points and its end.
    stops: Vec<usize>,
    stretches: Vec<Stretch>,
    whole: Rc<Run>,
}

/// A whole word, or a piece of one. `from` and `to` count the stops of the word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Part {
    word: usize,
    from: usize,
    to: usize,
}

/// A place in the text where a line can start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Position {
    word: usize,
    stop: usize,
}

impl Part {
    pub(crate) fn start(self) -> Position {
        Position {
            word: self.word,
            stop: self.from,
        }
    }

    pub(crate) fn starts_word(self) -> bool {
        self.from == 0
    }

    /// The pieces this part can start with, shortest first.
    pub(crate) fn cuts(self) -> impl Iterator<Item = Self> {
        (self.from + 1..self.to).map(move |to| Self { to, ..self })
    }
}

impl<'a> Words<'a> {
    /// `outline` is a share of the font size.
    pub(crate) fn new(
        text: &'a str,
        fonts: &'a FontPack,
        outline: f32,
        hyphenate: Option<Lang>,
    ) -> Self {
        let all = text
            .split_whitespace()
            .flat_map(|text| {
                let stretches = fonts.stretches(text);
                segments(text).into_iter().map(move |segment| {
                    let stretches = cut(&stretches, &segment);
                    let text = &text[segment.clone()];
                    let breaks = hyphenate.map_or_else(Vec::new, |lang| break_points(text, lang));
                    Word {
                        text,
                        space_before: segment.start == 0,
                        stops: [vec![0], breaks, vec![text.len()]].concat(),
                        whole: Rc::new(Run::new(fonts, text, &stretches, outline)),
                        stretches,
                    }
                })
            })
            .collect();
        Self {
            fonts,
            outline,
            all,
            space: symbol_run(fonts, " ", outline),
            pieces: RefCell::default(),
        }
    }

    /// The box that holds the drawn part of every word, or none when nothing is drawn.
    pub(crate) fn ink(&self) -> Option<Ink> {
        self.all
            .iter()
            .filter_map(|word| word.whole.ink)
            .reduce(Ink::union)
    }

    pub(crate) fn missing_glyphs(&self) -> Vec<char> {
        let can_split = self.all.iter().any(|word| word.stops.len() > 2);
        let hyphen = can_split.then(|| symbol_run(self.fonts, "-", self.outline));
        let has_space = self.all.iter().skip(1).any(|word| word.space_before);
        let space = has_space.then_some(&self.space);
        let mut missing: Vec<char> = self
            .all
            .iter()
            .map(|word| word.whole.as_ref())
            .chain(space)
            .chain(hyphen.as_ref())
            .flat_map(|run| run.missing().iter().copied())
            .collect();
        missing.sort_unstable();
        missing.dedup();
        missing
    }

    /// The tallest line height of the fonts that the words use.
    pub(crate) fn line_height(&self) -> f32 {
        let stretches = self.all.iter().flat_map(|word| &word.stretches);
        stretches
            .map(|stretch| self.fonts.font(stretch.font).line_height())
            .fold(0.0, f32::max)
    }

    /// Whether the text has white space right before `at`.
    pub(crate) fn has_space_before(&self, at: Position) -> bool {
        at.stop == 0 && self.all[at.word].space_before
    }

    pub(crate) fn space_before(&self, at: Position) -> f32 {
        if self.has_space_before(at) {
            self.space.advance
        } else {
            0.0
        }
    }

    pub(crate) fn first(&self) -> Option<Part> {
        self.whole(0)
    }

    pub(crate) fn end(&self) -> Position {
        Position {
            word: self.all.len(),
            stop: 0,
        }
    }

    /// Every part of one word that stops right before `end`, shortest first.
    pub(crate) fn parts_ending_at(&self, end: Position) -> Option<impl Iterator<Item = Part>> {
        let (word, to) = if end.stop > 0 {
            (end.word, end.stop)
        } else {
            let word = end.word.checked_sub(1)?;
            (word, self.all[word].stops.len() - 1)
        };
        Some((0..to).rev().map(move |from| Part { word, from, to }))
    }

    /// What comes after `part`: the rest of its word, or else the next word.
    pub(crate) fn after(&self, part: Part) -> Option<Part> {
        let end = self.all[part.word].stops.len() - 1;
        if part.to < end {
            Some(Part {
                from: part.to,
                to: end,
                ..part
            })
        } else {
            self.whole(part.word + 1)
        }
    }

    /// The next shorter way to split at the end of a line, when `piece` is such a split.
    pub(crate) fn shorter_piece(&self, piece: Part) -> Option<Part> {
        let to = piece.to - 1;
        let is_split = piece.to < self.all[piece.word].stops.len() - 1;
        (is_split && to > piece.from).then_some(Part { to, ..piece })
    }

    /// `part` with everything up to the end of its word.
    pub(crate) fn to_word_end(&self, part: Part) -> Part {
        Part {
            to: self.all[part.word].stops.len() - 1,
            ..part
        }
    }

    /// The most lines this text can take, with one piece on each.
    pub(crate) fn most_lines(&self) -> usize {
        self.all.iter().map(|word| word.stops.len() - 1).sum()
    }

    fn whole(&self, word: usize) -> Option<Part> {
        let stops = &self.all.get(word)?.stops;
        Some(Part {
            word,
            from: 0,
            to: stops.len() - 1,
        })
    }

    pub(crate) fn run(&self, part: Part) -> Rc<Run> {
        self.measured(part, Ending::Hyphen)
    }

    /// Never wider than a longer piece from the same start. A hyphen can break that.
    pub(crate) fn run_without_hyphen(&self, part: Part) -> Rc<Run> {
        self.measured(part, Ending::Open)
    }

    fn measured(&self, part: Part, ending: Ending) -> Rc<Run> {
        let word = &self.all[part.word];
        if part.from == 0 && part.to == word.stops.len() - 1 {
            return Rc::clone(&word.whole);
        }
        let mut pieces = self.pieces.borrow_mut();
        let run = pieces.entry((part, ending)).or_insert_with(|| {
            let text = match ending {
                Ending::Hyphen => self.text(part),
                Ending::Open => self.letters(part).to_owned(),
            };
            let stretches = self.stretches(part, text.len());
            Rc::new(Run::new(self.fonts, &text, &stretches, self.outline))
        });
        Rc::clone(run)
    }

    /// Every piece keeps the fonts of its whole word. Text after the letters is a hyphen.
    fn stretches(&self, part: Part, text_len: usize) -> Vec<Stretch> {
        let word = &self.all[part.word];
        let (from, to) = (word.stops[part.from], word.stops[part.to]);
        let mut stretches = cut(&word.stretches, &(from..to));
        let letters_end = to - from;
        if let Some(last) = stretches.last()
            && letters_end < text_len
        {
            stretches.push(Stretch {
                font: self.fonts.font_for_hyphen_after(last.font),
                range: letters_end..text_len,
            });
        }
        joined(stretches)
    }

    /// The letters of `part`, with a hyphen when the word goes on after it.
    pub(crate) fn text(&self, part: Part) -> String {
        let letters = self.letters(part);
        let goes_on = part.to < self.all[part.word].stops.len() - 1;
        let hyphen = if goes_on && !letters.ends_with('-') {
            "-"
        } else {
            ""
        };
        format!("{letters}{hyphen}")
    }

    fn letters(&self, part: Part) -> &str {
        let word = &self.all[part.word];
        &word.text[word.stops[part.from]..word.stops[part.to]]
    }
}

/// The stretches inside `range`, counted from its start.
fn cut(stretches: &[Stretch], range: &Range<usize>) -> Vec<Stretch> {
    stretches
        .iter()
        .filter(|stretch| stretch.range.start < range.end && stretch.range.end > range.start)
        .map(|stretch| Stretch {
            font: stretch.font,
            range: stretch.range.start.max(range.start) - range.start
                ..stretch.range.end.min(range.end) - range.start,
        })
        .collect()
}

fn symbol_run(fonts: &FontPack, symbol: &str, outline: f32) -> Run {
    let stretch = Stretch {
        font: fonts.font_for(symbol),
        range: 0..symbol.len(),
    };
    Run::new(fonts, symbol, &[stretch], outline)
}
