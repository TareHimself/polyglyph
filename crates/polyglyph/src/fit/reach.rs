use crate::region::{ROUNDING, Span};
use crate::shape::{Ink, Position, Run, Words};

/// For each line, the earliest place in the text it may start and still leave room for the rest.
///
/// This lets every word split without a hyphen and lines stay empty, so it never rules out a layout that fits.
pub(super) fn latest_starts(words: &Words, bars: &[Span], size: f32) -> Vec<Position> {
    let mut starts: Vec<Position> = bars
        .iter()
        .rev()
        .scan(words.end(), |start, bar| {
            let widest = (bar.width() + ROUNDING) / size;
            *start = earliest_start(words, *start, widest);
            Some(*start)
        })
        .collect();
    starts.reverse();
    starts
}

/// How far back a line that ends at `end` can start.
fn earliest_start(words: &Words, end: Position, widest: f32) -> Position {
    let mut start = end;
    let mut tail = Tail::default();
    while let Some(parts) = words.parts_ending_at(start) {
        let mut whole = None;
        for part in parts {
            let longer = tail.after(&words.run_without_hyphen(part));
            if longer.width() > widest {
                return start;
            }
            start = part.start();
            whole = Some(longer);
        }
        let Some(longer) = whole else {
            return start;
        };
        tail = longer.after_space(words.space_before(start));
    }
    start
}

/// The end of a line, measured from where it starts.
#[derive(Clone, Copy, Default)]
struct Tail {
    ink: Option<Ink>,
}

impl Tail {
    fn after(self, run: &Run) -> Self {
        let moved = self.ink.map(|ink| ink.moved_right(run.advance));
        Self {
            ink: run.ink.into_iter().chain(moved).reduce(Ink::union),
        }
    }

    fn after_space(self, space: f32) -> Self {
        Self {
            ink: self.ink.map(|ink| ink.moved_right(space)),
        }
    }

    fn width(self) -> f32 {
        self.ink.map_or(0.0, |ink| ink.right - ink.left)
    }
}
