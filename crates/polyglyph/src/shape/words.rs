use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use hypher::Lang;

use super::breaks::break_points;
use super::order::{Reading, cut_readings, levels, readings};
use super::pack::{Stretch, cut, joined};
use super::posture::{Piece, cut_pieces};
use super::segments::segments;
use super::shaper::{LineFlow, Shaper};
use super::{FontPack, Ink, Level, Measure, Run};

/// The words of a text, with every word and piece measured at most once.
///
/// Text without spaces counts as several words where a line can break without a hyphen.
pub(crate) struct Words<'a> {
    shaper: Shaper<'a>,
    all: Vec<Word<'a>>,
    space: Run,
    runs_of_parts: RefCell<HashMap<(Part, Ending), Rc<Run>>>,
}

/// How a piece is written when its word goes on after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Ending {
    Hyphen,
    Open,
}

struct Word<'a> {
    text: &'a str,
    /// The level of the white space right before the word, when there is some.
    space_before: Option<Level>,
    /// Where a part may start or end: the start of the word, its break points and its end.
    stops: Vec<usize>,
    stretches: Vec<Stretch>,
    pieces: Vec<Piece>,
    readings: Vec<Reading>,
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
        flow: LineFlow,
    ) -> Self {
        let shaper = Shaper::new(text, fonts, outline, flow);
        let base = flow.base_level();
        let levels = &levels(text, base);
        let source = text;
        let all = text
            .split_whitespace()
            .flat_map(|text| {
                let stretches = fonts.stretches(text);
                let range = source.substr_range(text);
                let range = range.expect("a word of the text is inside the text");
                let before = range.start.checked_sub(1);
                let space = before.map_or(base, |before| levels[before]);
                let levels = &levels[range];
                segments(text).into_iter().map(move |segment| {
                    let stretches = cut(&stretches, &segment);
                    let text = &text[segment.clone()];
                    let pieces = shaper.pieces(text);
                    let readings = readings(&levels[segment.clone()]);
                    let breaks = hyphenate.map_or_else(Vec::new, |lang| break_points(text, lang));
                    Word {
                        text,
                        space_before: (segment.start == 0).then_some(space),
                        stops: [vec![0], breaks, vec![text.len()]].concat(),
                        whole: Rc::new(shaper.run(text, &stretches, &pieces, &readings)),
                        stretches,
                        pieces,
                        readings,
                    }
                })
            })
            .collect();
        Self {
            all,
            space: shaper.symbol(" "),
            shaper,
            runs_of_parts: RefCell::default(),
        }
    }

    /// The box that holds the drawn part of every word, or none when nothing is drawn.
    pub(crate) fn ink(&self) -> Option<Ink> {
        self.all
            .iter()
            .filter_map(|word| word.whole.ink())
            .reduce(Ink::union)
    }

    pub(crate) fn missing_glyphs(&self) -> Vec<char> {
        let can_split = self.all.iter().any(|word| word.stops.len() > 2);
        let hyphen = can_split.then(|| self.shaper.symbol("-"));
        let has_space = self
            .all
            .iter()
            .skip(1)
            .any(|word| word.space_before.is_some());
        let space = has_space.then_some(&self.space);
        let mut missing: Vec<char> = self
            .all
            .iter()
            .map(|word| word.whole.as_ref())
            .chain(space)
            .chain(hyphen.as_ref())
            .flat_map(Run::missing)
            .collect();
        missing.sort_unstable();
        missing.dedup();
        missing
    }

    /// From one line to the next, as a share of the font size.
    pub(crate) fn line_height(&self) -> f32 {
        let stretches = self.all.iter().flat_map(|word| &word.stretches);
        self.shaper
            .line_height(stretches.map(|stretch| stretch.font))
    }

    /// The white space right before `at`, when the text has some.
    pub(crate) fn space_before(&self, at: Position) -> Option<(Level, Measure)> {
        let level = self.all[at.word].space_before.filter(|_| at.stop == 0)?;
        Some((level, self.space.parts[0].measure()))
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
        let mut runs = self.runs_of_parts.borrow_mut();
        let run = runs.entry((part, ending)).or_insert_with(|| {
            let text = match ending {
                Ending::Hyphen => self.text(part),
                Ending::Open => self.letters(part).to_owned(),
            };
            let stretches = self.stretches(part, text.len());
            let range = word.stops[part.from]..word.stops[part.to];
            let pieces = cut_pieces(&word.pieces, &range, text.len());
            let readings = cut_readings(&word.readings, &range, text.len());
            Rc::new(self.shaper.run(&text, &stretches, &pieces, &readings))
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
                font: self.shaper.fonts.font_for_hyphen_after(last.font),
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
