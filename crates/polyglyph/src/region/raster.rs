use std::ops::Range;

use super::cells::{cell_index, cells_covering, cells_within, coordinate};
use super::grid::Grid;
use super::outline::{Edge, Point};

/// Sets the cells that lie completely inside the edges.
pub(super) fn rasterize(edges: &[Edge], far_corner: Point) -> Grid {
    let mut grid = Grid::empty(cells_covering(far_corner.0), cells_covering(far_corner.1));
    for (y, mut crossings) in crossings_per_row(edges, grid.height)
        .into_iter()
        .enumerate()
    {
        crossings.sort_by(f32::total_cmp);
        for [start, end] in crossings.as_chunks().0 {
            grid.fill(y, centers_between(*start, *end), true);
        }
    }
    for edge in edges {
        clear_touched_cells(&mut grid, edge);
    }
    grid
}

/// Where the edges cross the middle of each row.
fn crossings_per_row(edges: &[Edge], height: usize) -> Vec<Vec<f32>> {
    let mut rows = vec![Vec::new(); height];
    for edge in edges {
        let crossed = centers_between(edge.upper.1, edge.lower.1);
        for (y, row) in rows
            .iter_mut()
            .enumerate()
            .take(crossed.end)
            .skip(crossed.start)
        {
            row.push(edge.x_at(coordinate(y) + 0.5));
        }
    }
    rows
}

/// The cells whose middle lies from `start` up to `end`.
fn centers_between(start: f32, end: f32) -> Range<usize> {
    cell_index((start - 0.5).ceil())..cell_index((end - 0.5).ceil())
}

fn clear_touched_cells(grid: &mut Grid, edge: &Edge) {
    let (upper, lower) = (edge.upper, edge.lower);
    for y in cells_within(upper.1)..cells_covering(lower.1) {
        let (a, b) = if upper.1 < lower.1 {
            let top = upper.1.max(coordinate(y));
            let bottom = lower.1.min(coordinate(y + 1));
            (edge.x_at(top), edge.x_at(bottom))
        } else {
            (upper.0, lower.0)
        };
        grid.fill(y, cells_within(a.min(b))..cells_covering(a.max(b)), false);
    }
}
