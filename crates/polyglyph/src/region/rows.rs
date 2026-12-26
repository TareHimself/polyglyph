use std::ops::Range;

use super::cells::{cells_covering, cells_within, coordinate};
use super::grid::Grid;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Span {
    pub(crate) left: f32,
    pub(crate) right: f32,
}

impl Span {
    pub(crate) fn width(self) -> f32 {
        self.right - self.left
    }

    pub(crate) fn overlap(self, other: Self) -> Option<Self> {
        let left = self.left.max(other.left);
        let right = self.right.min(other.right);
        (left < right).then_some(Self { left, right })
    }
}

/// The longest unbroken free span of each row of cells.
pub(crate) struct FreeRows {
    spans: Vec<Option<Span>>,
    used: Range<usize>,
    middle: f32,
}

impl FreeRows {
    pub(super) fn new(free: &Grid) -> Self {
        let spans: Vec<_> = (0..free.height)
            .map(|y| longest_span(free.row(y)))
            .collect();
        let first = spans.iter().position(Option::is_some).unwrap_or(0);
        let end = spans.iter().rposition(Option::is_some).map_or(0, |y| y + 1);
        Self {
            middle: middle_of_area(free),
            spans,
            used: first..end,
        }
    }

    pub(crate) fn has_room_for(&self, height: f32) -> bool {
        self.used.clone().any(|y| {
            let top = coordinate(y);
            self.span_between(top, top + height).is_some()
        })
    }

    pub(crate) fn top(&self) -> f32 {
        coordinate(self.used.start)
    }

    pub(crate) fn height(&self) -> f32 {
        coordinate(self.used.len())
    }

    pub(crate) fn bottom(&self) -> f32 {
        coordinate(self.used.end)
    }

    /// The height that has as much free area above it as below. A thin tail hardly moves it.
    pub(crate) fn middle(&self) -> f32 {
        self.middle
    }

    /// The columns that are free in every row between `top` and `bottom`.
    pub(crate) fn span_between(&self, top: f32, bottom: f32) -> Option<Span> {
        let first = cells_within(top);
        let end = cells_covering(bottom).max(first + 1);
        let mut rows = self.spans.get(first..end)?.iter().copied();
        let start = rows.next()??;
        rows.try_fold(start, |span, row| span.overlap(row?))
    }
}

fn middle_of_area(free: &Grid) -> f32 {
    let areas: Vec<usize> = (0..free.height)
        .map(|y| free.row(y).iter().filter(|&&is_free| is_free).count())
        .collect();
    let half = coordinate(areas.iter().sum()) / 2.0;
    let areas_to_bottom = areas.iter().scan(0, |total, area| {
        *total += area;
        Some(coordinate(*total))
    });
    let mut rows = areas_to_bottom.zip(&areas).enumerate();
    let reaches_half = rows.find(|&(_, (total, &area))| area > 0 && total >= half);
    reaches_half.map_or(0.0, |(y, (total, &area))| {
        coordinate(y + 1) - (total - half) / coordinate(area)
    })
}

fn longest_span(row: &[bool]) -> Option<Span> {
    let mut start = 0;
    let mut longest = 0..0;
    for run in row.chunk_by(|a, b| a == b) {
        let end = start + run.len();
        if run[0] && run.len() > longest.len() {
            longest = start..end;
        }
        start = end;
    }
    (!longest.is_empty()).then(|| Span {
        left: coordinate(longest.start),
        right: coordinate(longest.end),
    })
}
