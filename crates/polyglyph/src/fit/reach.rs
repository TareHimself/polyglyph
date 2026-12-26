use crate::region::{ROUNDING, Span};
use crate::shape::{Growth, LineMeasure, Position, Words};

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
    let mut tail = LineMeasure::empty(Growth::AtStart);
    while let Some(parts) = words.parts_ending_at(start) {
        for part in parts {
            let mut with_piece;
            let line = if part.starts_word() {
                &mut tail
            } else {
                with_piece = tail.clone();
                &mut with_piece
            };
            for piece in words.run_without_hyphen(part).parts.iter().rev() {
                line.add(piece.level, piece.measure());
            }
            if line.width() > widest {
                return start;
            }
            start = part.start();
        }
        if let Some((level, space)) = words.space_before(start) {
            tail.add(level, space);
        }
    }
    start
}
