//! Compares `fit` with a search that tries every possible line break.

mod blocks;
mod common;
mod letters;

use std::collections::HashMap;

use blocks::{SIZE, block_options, blocks};
use common::{FONT, font, options};
use letters::{around, letter_boxes, texts};
use polyglyph::{FitOptions, Region, SizeHit, VerticalAlign, fit};

const TEXTS: [&[&[&str]]; 6] = [
    &[
        &["NOW"],
        &["I"],
        &["AM"],
        &["UN", "BE", "LIEV", "ABLE"],
        &["NOTH", "ING"],
    ],
    &[
        &["SO"],
        &["WE"],
        &["MET"],
        &["WON", "DER", "FUL"],
        &["UN", "BE", "LIEV", "ABLE"],
        &["MEN"],
    ],
    &[&["I"], &["AM"], &["UN", "BE", "LIEV", "ABLE"]],
    &[&["UN", "BE", "LIEV", "ABLE"], &["AS"], &["IT"], &["IS"]],
    &[&["WHAT"], &["A"], &["WON", "DER", "FUL"], &["DAY"]],
    &[&["WON", "DER", "FUL"], &["UN", "BE", "LIEV", "ABLE"]],
];

type Position = (usize, usize);

struct Exhaustive<'a> {
    words: &'a [&'a [&'a str]],
    widths: HashMap<String, f32>,
}

impl Exhaustive<'_> {
    fn is_as_narrow_as(&mut self, text: &str, bar: f32) -> bool {
        self.width(text) <= bar
    }

    fn width(&mut self, text: &str) -> f32 {
        *self.widths.entry(text.into()).or_insert_with(|| {
            let corners = [(0.0, 0.0), (900.0, 0.0), (900.0, 40.0), (0.0, 40.0)];
            let region = Region::from_polygon(&corners).unwrap();
            let layout = fit(&region, text, &font(), &options(SIZE, SIZE)).unwrap();
            let drawn = around(&letter_boxes(&layout, &[FONT]));
            drawn.right - drawn.left
        })
    }

    fn fits(&mut self, (word, from): Position, bars: &[f32]) -> bool {
        if word == self.words.len() {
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
        for word in start.0..self.words.len() {
            let syllables = self.words[word];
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
            line = whole + " ";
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
    let words = exhaustive.words;
    let first = random.below(words.len());
    let last = first + random.below((words.len() - first).min(3));
    let mut text = words[first..last]
        .iter()
        .map(|word| word.concat() + " ")
        .collect::<String>();
    let syllables = words[last];
    let kept = 1 + random.below(syllables.len());
    text += &syllables[..kept].concat();
    if kept < syllables.len() {
        text.push('-');
    }
    (exhaustive.width(&text) + 0.5).ceil().max(12.0)
}

fn assert_agrees(exhaustive: &mut Exhaustive, widths: &[f32]) -> bool {
    let text = exhaustive
        .words
        .iter()
        .map(|word| word.concat())
        .collect::<Vec<_>>()
        .join(" ");
    let across_two_blocks: Vec<f32> = widths.windows(2).map(|w| w[0].min(w[1])).collect();
    let exists = [widths, &across_two_blocks]
        .into_iter()
        .any(|bars| (0..bars.len()).any(|top| exhaustive.fits((0, 0), &bars[top..])));
    let anywhere = FitOptions {
        vertical: VerticalAlign::Top,
        ..block_options()
    };
    let layout = fit(&blocks(widths), &text, &font(), &anywhere);
    let is_full_size = layout
        .as_ref()
        .is_ok_and(|found| found.size_hit == SizeHit::Max);
    let lines = layout.as_ref().map(texts);
    assert_eq!(is_full_size, exists, "{text} in {widths:?}: {lines:?}");
    exists
}

/// Counts the shapes that have no layout and the shapes that have one.
fn compare_on_random_shapes(words: &[&[&str]]) -> [usize; 2] {
    let mut random = Random(7);
    let mut exhaustive = Exhaustive {
        words,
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

#[test]
fn finds_a_layout_exactly_when_one_exists() {
    let found: Vec<[usize; 2]> = std::thread::scope(|scope| {
        let compared = TEXTS.map(|words| scope.spawn(|| compare_on_random_shapes(words)));
        compared.map(|thread| thread.join().unwrap()).to_vec()
    });
    let total = |exists: usize| found.iter().map(|counts| counts[exists]).sum::<usize>();
    assert!(total(0) > 100 && total(1) > 100, "{found:?}");
}

#[test]
fn a_line_takes_less_when_that_lets_a_later_word_split() {
    let mut exhaustive = Exhaustive {
        words: TEXTS[0],
        widths: HashMap::new(),
    };
    let widths = ["NOW I", "AM UNBELIEVABLE", "ABLE", "NOTHING"]
        .map(|text| (exhaustive.width(text) + 1.0).ceil());
    assert!(assert_agrees(&mut exhaustive, &widths));
}
