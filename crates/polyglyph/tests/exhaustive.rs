//! Compares `fit` with a search that tries every possible line break.

mod blocks;
mod common;
mod letters;

use std::collections::HashMap;

use blocks::{SIZE, block_options, blocks, corners};
use common::{FONT, font, options, pack};
use icu_properties::CodePointMapData;
use icu_properties::props::BidiClass;
use letters::{Rect, around, letter_boxes, texts};
use polyglyph::{
    ColumnAlign, Direction, Distance, FitOptions, FontPack, HorizontalAlign, Region, SizeHit,
    VerticalAlign, fit,
};
use unicode_bidi::{Level, ParagraphBidiInfo};

const JAPANESE: &[u8] = include_bytes!("fonts/NotoSansJP-Cut.ttf");
const ARABIC: &[u8] = include_bytes!("fonts/NotoSansArabic-Cut.ttf");
const HEBREW: &[u8] = include_bytes!("fonts/NotoSansHebrew-Cut.ttf");

struct Text {
    /// The parts of every word that can be on different lines with a hyphen.
    words: Words,
    font: fn() -> FontPack,
    font_files: &'static [&'static [u8]],
    size: f32,
    /// Makes a line of this font as tall as a block.
    line_gap: f32,
    direction: Direction,
}

const fn english(words: Words) -> Text {
    Text {
        words,
        font,
        font_files: &[FONT],
        size: SIZE,
        line_gap: 2.0,
        direction: Direction::LeftToRight,
    }
}

const fn japanese(words: Words) -> Text {
    Text {
        words,
        font: || pack(&[JAPANESE]),
        font_files: &[JAPANESE],
        size: 15.0,
        line_gap: 3.0,
        direction: Direction::LeftToRight,
    }
}

const fn in_columns(words: Words, align: ColumnAlign) -> Text {
    Text {
        line_gap: 10.0,
        direction: Direction::Columns(align),
        ..japanese(words)
    }
}

const fn both_ways(words: Words, direction: Direction) -> Text {
    Text {
        words,
        font: || pack(&[ARABIC, HEBREW]),
        font_files: &[ARABIC, HEBREW],
        size: 10.0,
        line_gap: 3.0,
        direction,
    }
}

const ENGLISH: [Text; 6] = [
    english(&[
        &["NOW"],
        &[" I"],
        &[" AM"],
        &[" UN", "BE", "LIEV", "ABLE"],
        &[" NOTH", "ING"],
    ]),
    english(&[
        &["SO"],
        &[" WE"],
        &[" MET"],
        &[" WON", "DER", "FUL"],
        &[" UN", "BE", "LIEV", "ABLE"],
        &[" MEN"],
    ]),
    english(&[&["I"], &[" AM"], &[" UN", "BE", "LIEV", "ABLE"]]),
    english(&[&["UN", "BE", "LIEV", "ABLE"], &[" AS"], &[" IT"], &[" IS"]]),
    english(&[&["WHAT"], &[" A"], &[" WON", "DER", "FUL"], &[" DAY"]]),
    english(&[&["WON", "DER", "FUL"], &[" UN", "BE", "LIEV", "ABLE"]]),
];

type Words = &'static [&'static [&'static str]];

const WITHOUT_SPACES: [Words; 6] = [
    &[
        &["今"],
        &["日"],
        &["は"],
        &["天"],
        &["気"],
        &["が"],
        &["い"],
        &["い。"],
    ],
    &[
        &["「えっ、"],
        &["本"],
        &["当？」"],
        &["と"],
        &["言"],
        &["う。"],
    ],
    &[&["スー"], &["パー"], &["へ"], &["行"], &["こ"], &["う！"]],
    &[&["你"], &["好，"], &["天"], &["气"], &["真"], &["好！"]],
    &[
        &["彼"],
        &["は"],
        &["UN", "BE", "LIEV", "ABLE"],
        &["な"],
        &[" 天"],
        &["気"],
    ],
    &[
        &["今"],
        &["日"],
        &["は"],
        &[" WON", "DER", "FUL！"],
        &["と"],
        &[" 言"],
        &["う。"],
    ],
];

const BOTH_WAYS: [Words; 6] = [
    &[
        &["مرحبا"],
        &[" يا"],
        &[" WON", "DER", "FUL"],
        &[" صديقي"],
        &[" 123"],
        &[" اليوم!"],
    ],
    &[
        &["שלום"],
        &[" (UN", "BE", "LIEV", "ABLE)"],
        &[" חבר"],
        &[" 45%"],
        &[" JOHN"],
        &[" לך"],
    ],
    &[
        &["قال"],
        &[" UN", "BE", "LIEV", "ABLE"],
        &[" NOW"],
        &[" ثم"],
        &[" ذهب؟"],
    ],
    &[
        &["THE"],
        &[" كتاب"],
        &[" جديد"],
        &[" IS"],
        &[" WON", "DER", "FUL"],
        &[" שלי"],
    ],
    &[
        &["אבג"],
        &[" 12"],
        &[" 34"],
        &[" WE"],
        &[" בוא"],
        &[" הנה"],
        &[" 5,"],
    ],
    &[
        &["١٢٣"],
        &[" كم"],
        &[" 77"],
        &[" MEN"],
        &[" הם"],
        &[" \"UN", "BE", "LIEV", "ABLE\""],
    ],
];

type Position = (usize, usize);

struct Exhaustive<'a> {
    text: &'a Text,
    widths: HashMap<String, f32>,
}

impl Exhaustive<'_> {
    fn is_as_narrow_as(&mut self, text: &str, bar: f32) -> bool {
        self.width(text) <= bar
    }

    fn width(&mut self, text: &str) -> f32 {
        let text = text.trim_start();
        if let Some(&width) = self.widths.get(text) {
            return width;
        }
        let width = match self.text.direction {
            Direction::LeftToRight | Direction::RightToLeft => self.width_of_row(text),
            Direction::Columns(_) => self.height_of_column(text),
        };
        self.widths.insert(text.into(), width);
        width
    }

    fn width_of_row(&self, line: &str) -> f32 {
        let corners = [(0.0, 0.0), (900.0, 0.0), (900.0, 40.0), (0.0, 40.0)];
        let drawn = self.drawn_in(&corners, &self.as_seen(line), Direction::LeftToRight);
        drawn.right - drawn.left
    }

    /// `line` for a row from left to right, with invisible marks around each part that keep the parts in
    /// the order they are seen inside the whole text.
    fn as_seen(&self, line: &str) -> String {
        let base = match self.text.direction {
            Direction::RightToLeft => Level::rtl(),
            Direction::LeftToRight | Direction::Columns(_) => Level::ltr(),
        };
        let text = self.text.words.concat().concat();
        let letters = match line.strip_suffix('-') {
            Some(letters) if !text.contains(line) => letters,
            _ => line,
        };
        let hyphen = &line[letters.len()..];
        let start = text.find(letters).unwrap();
        let classes = CodePointMapData::<BidiClass>::new();
        let info = ParagraphBidiInfo::new_with_data_source(&classes, &text, Some(base));
        if !info.has_rtl() {
            return line.into();
        }
        let end = start + letters.len();
        let (levels, parts) = info.visual_runs(start..end);
        let isolated = parts.into_iter().map(|part| {
            let mark = if levels[part.start].is_rtl() {
                '\u{2067}'
            } else {
                '\u{2066}'
            };
            let hyphen = if part.end == end { hyphen } else { "" };
            format!("{mark}{}{hyphen}\u{2069}", &text[part])
        });
        isolated.collect()
    }

    /// From the start of the first cell, which is at the top of the region.
    fn height_of_column(&self, text: &str) -> f32 {
        let corners = [(0.0, 0.0), (40.0, 0.0), (40.0, 900.0), (0.0, 900.0)];
        self.drawn_in(&corners, text, self.text.direction).bottom
    }

    fn drawn_in(&self, corners: &[(f32, f32)], text: &str, direction: Direction) -> Rect {
        let options = FitOptions {
            vertical: VerticalAlign::Top,
            direction,
            ..options(self.text.size, self.text.size)
        };
        let region = Region::from_polygon(corners).unwrap();
        let layout = fit(&region, text, &(self.text.font)(), &options).unwrap();
        let mut letters = letter_boxes(&layout, self.text.font_files);
        letters.retain(|letter| letter.left < letter.right);
        around(&letters)
    }

    /// Whether the text fits on the lines from one of `bars` on.
    fn fits_somewhere(&mut self, bars: &[f32]) -> bool {
        (0..bars.len()).any(|top| match self.text.direction {
            Direction::Columns(ColumnAlign::SameHeight) => (top + 1..=bars.len()).any(|end| {
                let shared = bars[top..end].iter().copied().fold(f32::MAX, f32::min);
                self.fits((0, 0), &vec![shared; end - top])
            }),
            Direction::LeftToRight
            | Direction::RightToLeft
            | Direction::Columns(ColumnAlign::Separate) => self.fits((0, 0), &bars[top..]),
        })
    }

    fn fits(&mut self, (word, from): Position, bars: &[f32]) -> bool {
        if word == self.text.words.len() {
            return true;
        }
        let Some((&bar, below)) = bars.split_first() else {
            return false;
        };
        self.line_ends((word, from), bar, below.first())
            .into_iter()
            .any(|end| self.fits(end, below))
    }

    fn line_ends(&mut self, start: Position, bar: f32, next: Option<&f32>) -> Vec<Position> {
        let mut ends = Vec::new();
        let mut line = String::new();
        let mut from = start.1;
        for word in start.0..self.text.words.len() {
            let syllables = self.text.words[word];
            let whole = format!("{line}{}", syllables[from..].concat());
            if !self.is_as_narrow_as(&whole, bar) {
                let moves_down = from == 0
                    && next.is_some_and(|&next| self.is_as_narrow_as(&syllables.concat(), next));
                let cuts = if moves_down {
                    0..0
                } else {
                    from + 1..syllables.len()
                };
                for to in cuts {
                    let piece = format!("{line}{}-", syllables[from..to].concat());
                    if self.is_as_narrow_as(&piece, bar) {
                        ends.push((word, to));
                    }
                }
                break;
            }
            ends.push((word + 1, 0));
            line = whole;
            from = 0;
        }
        ends
    }
}

struct Random(u32);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        usize::try_from(self.0 >> 16).unwrap() % limit
    }
}

/// A block just wide enough for a random stretch of the text, so that every pixel matters.
fn tight_width(exhaustive: &mut Exhaustive, random: &mut Random) -> f32 {
    let words = exhaustive.text.words;
    let first = random.below(words.len());
    let last = first + random.below((words.len() - first).min(3));
    let mut text = words[first..last]
        .iter()
        .map(|word| word.concat())
        .collect::<String>();
    let syllables = words[last];
    let kept = 1 + random.below(syllables.len());
    text += &syllables[..kept].concat();
    if kept < syllables.len() {
        text.push('-');
    }
    (exhaustive.width(&text) + 0.5).ceil().max(12.0)
}

/// The blocks after a quarter turn clockwise: the first one is at the right, and all hang from the top.
fn blocks_side_by_side(heights: &[f32]) -> Region {
    let turned = corners(heights).into_iter().map(|(x, y)| (-y, x));
    Region::from_polygon(&turned.collect::<Vec<_>>()).unwrap()
}

fn assert_agrees(exhaustive: &mut Exhaustive, widths: &[f32]) -> bool {
    let text = exhaustive.text.words.concat().concat();
    let across_two_blocks: Vec<f32> = widths.windows(2).map(|w| w[0].min(w[1])).collect();
    let exists = [widths, &across_two_blocks]
        .into_iter()
        .any(|bars| exhaustive.fits_somewhere(bars));
    let direction = exhaustive.text.direction;
    let region = match direction {
        Direction::LeftToRight | Direction::RightToLeft => blocks(widths),
        Direction::Columns(_) => blocks_side_by_side(widths),
    };
    let anywhere = FitOptions {
        vertical: VerticalAlign::Top,
        horizontal: HorizontalAlign::Start,
        direction,
        line_gap: Distance::new(exhaustive.text.line_gap).unwrap(),
        ..block_options(exhaustive.text.size)
    };
    let layout = fit(&region, &text, &(exhaustive.text.font)(), &anywhere);
    let is_full_size = layout
        .as_ref()
        .is_ok_and(|found| found.size_hit == SizeHit::Max);
    let lines = layout.as_ref().map(texts);
    assert_eq!(is_full_size, exists, "{text} in {widths:?}: {lines:?}");
    exists
}

/// Counts the shapes that have no layout and the shapes that have one.
fn compare_on_random_shapes(text: &Text) -> [usize; 2] {
    let mut random = Random(7);
    let mut exhaustive = Exhaustive {
        text,
        widths: HashMap::new(),
    };
    let mut found = [0, 0];
    for _ in 0..150 {
        let lines = 3 + random.below(3);
        let widths: Vec<f32> = (0..lines)
            .map(|_| tight_width(&mut exhaustive, &mut random))
            .collect();
        found[usize::from(assert_agrees(&mut exhaustive, &widths))] += 1;
    }
    found
}

/// Needs more than `enough` shapes with a layout, and as many without one.
fn assert_finds_every_layout(texts: &[Text], enough: usize) {
    let found: Vec<[usize; 2]> = std::thread::scope(|scope| {
        let compared: Vec<_> = texts
            .iter()
            .map(|text| scope.spawn(|| compare_on_random_shapes(text)))
            .collect();
        let finished = compared.into_iter().map(|thread| thread.join().unwrap());
        finished.collect()
    });
    let total = |exists: usize| found.iter().map(|counts| counts[exists]).sum::<usize>();
    assert!(total(0) > enough && total(1) > enough, "{found:?}");
}

#[test]
fn finds_a_layout_exactly_when_one_exists() {
    assert_finds_every_layout(&ENGLISH, 100);
}

#[test]
fn finds_a_layout_without_spaces_exactly_when_one_exists() {
    assert_finds_every_layout(&WITHOUT_SPACES.map(japanese), 100);
}

#[test]
fn finds_columns_exactly_when_they_exist() {
    let [_, texts @ .., _] = WITHOUT_SPACES;
    for align in [ColumnAlign::SameHeight, ColumnAlign::Separate] {
        assert_finds_every_layout(&texts.map(|words| in_columns(words, align)), 50);
    }
}

#[test]
fn finds_a_layout_with_both_directions_exactly_when_one_exists() {
    for direction in [Direction::LeftToRight, Direction::RightToLeft] {
        assert_finds_every_layout(&BOTH_WAYS.map(|words| both_ways(words, direction)), 50);
    }
}

#[test]
fn a_line_takes_less_when_that_lets_a_later_word_split() {
    let mut exhaustive = Exhaustive {
        text: &ENGLISH[0],
        widths: HashMap::new(),
    };
    let widths = ["NOW I", "AM UNBELIEVABLE", "ABLE", "NOTHING"]
        .map(|text| (exhaustive.width(text) + 1.0).ceil());
    assert!(assert_agrees(&mut exhaustive, &widths));
}
