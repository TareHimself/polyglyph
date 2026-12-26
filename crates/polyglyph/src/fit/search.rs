use super::fill::{FilledLine, fill};
use super::options::RowAligns;
use super::{
    ColumnAlign, Direction, FitOptions, Glyph, HorizontalAlign, Layout, Line, SizeHit,
    VerticalAlign,
};
use crate::region::{
    CellScale, FreeRows, ROUNDING, Span, cell_index, cells_covering, cells_within, coordinate,
};
use crate::shape::{Ink, Level, PlacedGlyph, Words, reorder_visual};

/// How far the middle of the text may be from the middle of the region, as a share of the font size.
const CLOSE_TO_MIDDLE: f32 = 0.5;

/// Everything but `options` is measured in cells or as a share of the font size.
///
/// Columns are searched as the rows of a turned region.
pub(super) struct Search<'a> {
    pub(super) rows: &'a FreeRows,
    pub(super) scale: CellScale,
    pub(super) words: &'a Words<'a>,
    pub(super) ink: Ink,
    pub(super) line_height: f32,
    pub(super) options: &'a FitOptions,
    pub(super) aligns: RowAligns,
}

/// A word or a space of a line, or a part of a word with one level.
struct LinePiece {
    level: Level,
    glyphs: Vec<PlacedGlyph>,
    advance: f32,
}

/// Where the lines go at one size: the first one starts at `top`, each next one `step` lower.
///
/// `step` is a whole number of cells, so a whole cell start touches the fewest rows on every line.
#[derive(Clone, Copy)]
struct Stack {
    top: f32,
    step: f32,
    size: f32,
}

struct Attempt {
    stack: Stack,
    lines: Vec<FilledLine>,
}

/// The best place at one size, with that size in the units of the region.
struct Fitted {
    attempt: Attempt,
    size: f32,
    size_hit: SizeHit,
}

impl Search<'_> {
    /// The largest size whose best place is close enough, or else the largest size that fits.
    pub(super) fn best_layout(&self) -> Option<Layout> {
        let mut fitting = self.fitting_sizes();
        let largest = fitting.next()?;
        let is_close = |fitted: &Fitted| self.is_close_enough(&fitted.attempt);
        let best = if is_close(&largest) {
            largest
        } else {
            fitting.find(is_close).unwrap_or(largest)
        };
        Some(self.layout(&best))
    }

    /// Every size that fits, largest first.
    fn fitting_sizes(&self) -> impl Iterator<Item = Fitted> {
        let tallest = (self.rows.height() + ROUNDING) / self.ink.height();
        let FitOptions {
            sizes, tolerance, ..
        } = self.options;
        sizes
            .descending(*tolerance)
            .map(|(size, size_hit)| (size, self.scale.to_cells(size), size_hit))
            .skip_while(move |&(_, size_in_cells, _)| size_in_cells > tallest)
            .filter_map(|(size, size_in_cells, size_hit)| {
                let attempt = self.best_attempt(size_in_cells)?;
                Some(Fitted {
                    attempt,
                    size,
                    size_hit,
                })
            })
    }

    /// The place closest to where the vertical alignment asks for. Among places that are off by the
    /// same number of whole cells, one that is close enough, and then the one with the fewest lines.
    fn best_attempt(&self, size: f32) -> Option<Attempt> {
        let step = coordinate(cells_covering(self.line_height * size + self.line_gap()).max(1));
        self.tops(step, size)
            .into_iter()
            .filter_map(|top| self.attempt(Stack { top, step, size }))
            .min_by_key(|attempt| {
                let offset = self.offset_from_alignment(attempt);
                let rounded = cell_index((offset / ROUNDING).round());
                let is_too_far = !self.is_close_enough(attempt);
                (
                    cells_within(offset),
                    is_too_far,
                    attempt.lines.len(),
                    rounded,
                )
            })
    }

    fn is_close_enough(&self, attempt: &Attempt) -> bool {
        match self.aligns.of_rows {
            VerticalAlign::Center => {
                self.offset_from_alignment(attempt) <= CLOSE_TO_MIDDLE * attempt.stack.size
            }
            VerticalAlign::Top | VerticalAlign::Bottom => true,
        }
    }

    fn offset_from_alignment(&self, attempt: &Attempt) -> f32 {
        let Attempt { stack, lines } = attempt;
        let bottom = stack.top_of(lines.len() - 1) + self.ink.height() * stack.size;
        match self.aligns.of_rows {
            VerticalAlign::Top => stack.top - self.rows.top(),
            VerticalAlign::Center => (f32::midpoint(stack.top, bottom) - self.rows.middle()).abs(),
            VerticalAlign::Bottom => self.rows.bottom() - bottom,
        }
    }

    /// The places to try for the first line: every whole cell, and where each number of lines is
    /// exactly in the middle or ends exactly at the bottom.
    fn tops(&self, step: f32, size: f32) -> Vec<f32> {
        let line = self.ink.height() * size;
        let spare = (self.rows.height() - line).max(0.0);
        let most_lines = cells_within(spare / step).min(self.words.most_lines() - 1) + 1;
        let whole_cells = (0..=cells_within(spare)).map(coordinate);
        let heights = || (0..most_lines).map(|below| coordinate(below) * step);
        let at_bottom = heights().map(|height| (spare - height).max(0.0));
        let middle = self.rows.middle() - self.rows.top();
        let in_middle = heights()
            .map(|height| middle - f32::midpoint(height, line))
            .filter(|&start| start >= 0.0);
        whole_cells
            .chain(at_bottom)
            .chain(in_middle)
            .map(|start| self.rows.top() + start)
            .collect()
    }

    /// In cells. A gap taller than the shape leaves room for one line, however tall it is.
    fn line_gap(&self) -> f32 {
        let gap = self.scale.to_cells(self.options.line_gap.get());
        gap.min(self.rows.height())
    }

    fn attempt(&self, stack: Stack) -> Option<Attempt> {
        let bars = self.bars(stack);
        let lines = match self.options.direction {
            Direction::Columns(ColumnAlign::SameHeight) => self.fill_evenly(&bars, stack.size),
            Direction::LeftToRight
            | Direction::RightToLeft
            | Direction::Columns(ColumnAlign::Separate) => fill(self.words, &bars, stack.size),
        }?;
        Some(Attempt { stack, lines })
    }

    /// Uses the fewest bars that hold the text, each cut to the part that all of them share.
    fn fill_evenly(&self, bars: &[Span], size: f32) -> Option<Vec<FilledLine>> {
        let first = *bars.first()?;
        let shared = bars.iter().scan(Some(first), |shared, &bar| {
            *shared = shared.and_then(|shared| shared.overlap(bar));
            *shared
        });
        shared
            .zip(1..)
            .find_map(|(shared, count)| fill(self.words, &vec![shared; count], size))
    }

    /// The free span of each line, down to the first one that has none.
    fn bars(&self, stack: Stack) -> Vec<Span> {
        let height = self.ink.height() * stack.size;
        (0..self.words.most_lines())
            .map(|line| stack.top_of(line))
            .map_while(|top| self.rows.span_between(top, top + height))
            .collect()
    }

    fn layout(&self, fitted: &Fitted) -> Layout {
        let Fitted {
            attempt,
            size,
            size_hit,
        } = fitted;
        let stack = attempt.stack;
        let widths = attempt.lines.iter().map(FilledLine::width);
        let longest = widths.fold(0.0, f32::max);
        let lines = attempt.lines.iter().enumerate().map(|(index, line)| {
            let baseline = stack.top_of(index) - self.ink.top * stack.size;
            self.place(line, baseline, stack.size, longest)
        });
        Layout {
            size: *size,
            size_hit: *size_hit,
            lines: lines.collect(),
        }
    }

    /// `longest` is the width of the longest line, as a share of the font size.
    fn place(&self, line: &FilledLine, baseline: f32, size: f32, longest: f32) -> Line {
        let width = match self.options.direction {
            Direction::Columns(ColumnAlign::SameHeight) => longest,
            Direction::LeftToRight
            | Direction::RightToLeft
            | Direction::Columns(ColumnAlign::Separate) => line.width(),
        };
        let spare = line.bar.width() - width * size;
        let shift = match self.aligns.in_row {
            HorizontalAlign::Start => 0.0,
            HorizontalAlign::Center => spare / 2.0,
            HorizontalAlign::End => spare,
        };
        let origin = line.bar.left + shift - line.left() * size;
        let pieces = self.pieces_of(line);
        let levels: Vec<Level> = pieces.iter().map(|piece| piece.level).collect();
        let mut pen = 0.0;
        let mut glyphs = Vec::new();
        for index in reorder_visual(&levels) {
            let piece = &pieces[index];
            glyphs.extend(piece.glyphs.iter().map(|glyph| {
                let x = origin + (pen + glyph.x) * size;
                let y = baseline + glyph.y * size;
                let (x, y) = self.point_on_page((x, y));
                Glyph {
                    font: glyph.font,
                    id: glyph.id,
                    x,
                    y,
                    turned: glyph.turned,
                }
            }));
            pen += piece.advance;
        }
        Line {
            text: self.text_of(line),
            glyphs,
        }
    }

    fn pieces_of(&self, line: &FilledLine) -> Vec<LinePiece> {
        let mut pieces = Vec::new();
        for (index, placed) in line.parts.iter().enumerate() {
            let space = self.words.space_before(placed.part.start());
            if index > 0
                && let Some((level, space)) = space
            {
                pieces.push(LinePiece {
                    level,
                    glyphs: Vec::new(),
                    advance: space.advance,
                });
            }
            for part in &self.words.run(placed.part).parts {
                pieces.push(LinePiece {
                    level: part.level,
                    glyphs: part.glyphs.clone(),
                    advance: part.advance,
                });
            }
        }
        pieces
    }

    fn point_on_page(&self, in_cells: (f32, f32)) -> (f32, f32) {
        let (x, y) = self.scale.point_from_cells(in_cells);
        match self.options.direction {
            Direction::LeftToRight | Direction::RightToLeft => (x, y),
            Direction::Columns(_) => (-y, x),
        }
    }

    fn text_of(&self, line: &FilledLine) -> String {
        let mut text = String::new();
        for placed in &line.parts {
            if !text.is_empty() && self.words.space_before(placed.part.start()).is_some() {
                text.push(' ');
            }
            text += &self.words.text(placed.part);
        }
        text
    }
}

impl Stack {
    fn top_of(self, line: usize) -> f32 {
        self.top + coordinate(line) * self.step
    }
}
