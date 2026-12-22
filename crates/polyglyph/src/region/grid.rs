#[derive(Debug, Clone)]
pub(super) struct Grid {
    pub(super) width: usize,
    pub(super) height: usize,
    cells: Vec<bool>,
}

impl Grid {
    pub(super) fn empty(width: usize, height: usize) -> Self {
        Self::from_fn(width, height, |_, _| false)
    }

    pub(super) fn from_fn(
        width: usize,
        height: usize,
        is_set: impl Fn(usize, usize) -> bool,
    ) -> Self {
        let cells = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| is_set(x, y))
            .collect();
        Self {
            width,
            height,
            cells,
        }
    }

    pub(super) fn is_set(&self, x: usize, y: usize) -> bool {
        self.cells[y * self.width + x]
    }

    pub(super) fn row(&self, y: usize) -> &[bool] {
        &self.cells[y * self.width..(y + 1) * self.width]
    }

    /// Sets or clears the part of `columns` that lies on the grid.
    pub(super) fn fill(&mut self, y: usize, columns: std::ops::Range<usize>, is_set: bool) {
        let row = &mut self.cells[y * self.width..(y + 1) * self.width];
        let end = columns.end.min(row.len());
        row[columns.start.min(end)..end].fill(is_set);
    }
}
