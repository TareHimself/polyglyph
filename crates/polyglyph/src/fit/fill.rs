use std::collections::HashSet;

use super::reach::latest_starts;
use crate::region::{ROUNDING, Span};
use crate::shape::{Ink, Part, Position, Run, Words};

/// The words of one line. Distances are a share of the font size.
pub(super) struct FilledLine {
    pub(super) bar: Span,
    pub(super) parts: Vec<PlacedPart>,
}

#[derive(Clone, Copy)]
pub(super) struct PlacedPart {
    pub(super) part: Part,
    pub(super) x: f32,
    /// What the line measures up to and including this part.
    ink: Option<Ink>,
    pen: f32,
}

impl FilledLine {
    fn empty(bar: Span) -> Self {
        let parts = Vec::new();
        Self { bar, parts }
    }

    /// From the first drawn edge to the last, without the blank space beside the letters.
    pub(super) fn width(&self) -> f32 {
        self.parts.last().map_or(0.0, PlacedPart::line_width)
    }

    pub(super) fn left(&self) -> f32 {
        let ink = self.parts.last().and_then(|last| last.ink);
        ink.map_or(0.0, |ink| ink.left)
    }

    fn next_part(&self, part: Part, run: &Run, space: f32) -> PlacedPart {
        let last = self.parts.last();
        let x = last.map_or(0.0, |last| last.pen + space);
        let line_ink = last.and_then(|last| last.ink);
        let ink = run.ink.map(|ink| ink.moved_right(x));
        PlacedPart {
            part,
            x,
            ink: line_ink.into_iter().chain(ink).reduce(Ink::union),
            pen: x + run.advance,
        }
    }
}

impl PlacedPart {
    fn line_width(&self) -> f32 {
        self.ink.map_or(0.0, |ink| ink.right - ink.left)
    }
}

enum Step {
    /// The part goes on this line, and what follows may too.
    Place(PlacedPart),
    /// The piece goes on this line and ends it with a hyphen.
    Split(PlacedPart),
    MoveOn,
    /// The rest of the text cannot go on from here.
    Stuck,
}

/// Puts every word on the bars in order. None when no way to break the lines fits.
///
/// Each line takes as much as it can. When that leads nowhere, earlier lines take less.
pub(super) fn fill(words: &Words, bars: &[Span], size: f32) -> Option<Vec<FilledLine>> {
    let first = words.first()?;
    let mut choices = Choices {
        words,
        latest_starts: latest_starts(words, bars, size),
        dead_ends: HashSet::new(),
        done: Vec::new(),
    };
    if !choices.can_continue_with(first) {
        return None;
    }
    let mut line = FilledLine::empty(*bars.first()?);
    let mut next = Some(first);
    while let Some(part) = next {
        let next_bar = bars.get(choices.done.len() + 1).copied();
        next = match next_step(words, &line, part, next_bar, size) {
            Step::Place(placed) => {
                line.parts.push(placed);
                next = words.after(part);
                continue;
            }
            Step::Split(placed) => {
                line.parts.push(placed);
                choices.done.push(line);
                Some(choices.continue_with(words.after(placed.part)?)?)
            }
            Step::MoveOn => {
                choices.done.push(line);
                Some(choices.continue_with(part)?)
            }
            Step::Stuck => {
                let start = line.parts.first().map_or(part, |first| first.part);
                choices.rule_out(words.to_word_end(start));
                Some(choices.take_back()?)
            }
        };
        line = FilledLine::empty(bars[choices.done.len()]);
    }
    choices.done.push(line);
    Some(choices.done)
}

/// The finished lines, and what is known about where the next line can start.
struct Choices<'a> {
    words: &'a Words<'a>,
    latest_starts: Vec<Position>,
    dead_ends: HashSet<(usize, Part)>,
    done: Vec<FilledLine>,
}

impl Choices<'_> {
    fn can_continue_with(&self, next: Part) -> bool {
        let line = self.done.len();
        let is_far_enough = |latest: &Position| next.start() >= *latest;
        self.latest_starts.get(line).is_some_and(is_far_enough)
            && !self.dead_ends.contains(&(line, next))
    }

    fn rule_out(&mut self, next: Part) {
        self.dead_ends.insert((self.done.len(), next));
    }

    /// `next` when the rest can still fit from there, or else an earlier choice.
    fn continue_with(&mut self, next: Part) -> Option<Part> {
        if self.can_continue_with(next) {
            Some(next)
        } else {
            self.take_back()
        }
    }

    /// Changes the end of the closest line that has another choice, and returns what comes next.
    ///
    /// A split piece gets shorter first. After that, the whole part moves down.
    fn take_back(&mut self) -> Option<Part> {
        loop {
            let line = self.done.last_mut()?;
            let last = line.parts.pop()?.part;
            let next = if let Some(shorter) = self.words.shorter_piece(last) {
                let run = self.words.run(shorter);
                let space = self.words.space_before(shorter.start());
                let placed = line.next_part(shorter, &run, space);
                line.parts.push(placed);
                self.words.after(shorter)?
            } else {
                self.words.to_word_end(last)
            };
            if line.parts.is_empty() {
                self.done.pop();
                self.rule_out(next);
            } else if self.can_continue_with(next) {
                return Some(next);
            }
        }
    }
}

fn next_step(
    words: &Words,
    line: &FilledLine,
    part: Part,
    next_bar: Option<Span>,
    size: f32,
) -> Step {
    let place = |line: &FilledLine, part: Part| {
        let space = words.space_before(part.start());
        let placed = line.next_part(part, &words.run(part), space);
        (placed.line_width() * size <= line.bar.width() + ROUNDING).then_some(placed)
    };
    if let Some(placed) = place(line, part) {
        return Step::Place(placed);
    }
    let Some(next_bar) = next_bar else {
        return Step::Stuck;
    };
    let move_on = if line.parts.is_empty() {
        Step::Stuck
    } else {
        Step::MoveOn
    };
    if part.starts_word() && place(&FilledLine::empty(next_bar), part).is_some() {
        return move_on;
    }
    let pieces = part.cuts().map_while(|piece| place(line, piece));
    pieces.last().map_or(move_on, Step::Split)
}
