use super::cells::{ROUNDING, cells_covering, coordinate};
use super::grid::Grid;

/// Keeps the cells that are at least `inset` away from everything outside the shape.
pub(super) fn keep_inset(shape: &Grid, inset: f32) -> Grid {
    let beyond_the_grid = coordinate(shape.width + shape.height);
    let reaches = reach_per_row_offset(inset.min(beyond_the_grid));
    let distances: Vec<Vec<usize>> = (0..shape.height)
        .map(|y| columns_to_outside(shape.row(y)))
        .collect();
    let is_clear =
        |x: usize, y: usize, reach: usize| distances.get(y).is_some_and(|row| row[x] > reach);
    Grid::from_fn(shape.width, shape.height, |x, y| {
        shape.is_set(x, y)
            && reaches.iter().enumerate().all(|(offset, &reach)| {
                is_clear(x, y + offset, reach)
                    && y.checked_sub(offset)
                        .is_some_and(|above| is_clear(x, above, reach))
            })
    })
}

/// How many columns an outside cell blocks to each side, by how many rows away it is.
fn reach_per_row_offset(inset: f32) -> Vec<usize> {
    (0..=cells_covering(inset))
        .map(|offset| coordinate(offset.saturating_sub(1)))
        .filter(|&gap| gap < inset - ROUNDING)
        .map(|gap| cells_covering((inset * inset - gap * gap).sqrt()))
        .collect()
}

fn columns_to_outside(row: &[bool]) -> Vec<usize> {
    let from_left = run_lengths(row.iter());
    let from_right = run_lengths(row.iter().rev());
    from_left
        .into_iter()
        .zip(from_right.into_iter().rev())
        .map(|(left, right)| left.min(right))
        .collect()
}

fn run_lengths<'a>(cells: impl Iterator<Item = &'a bool>) -> Vec<usize> {
    cells
        .scan(0, |run, &inside| {
            *run = if inside { *run + 1 } else { 0 };
            Some(*run)
        })
        .collect()
}
