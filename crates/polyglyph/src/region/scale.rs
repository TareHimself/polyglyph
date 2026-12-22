use super::outline::Point;

/// Converts between the units of a shape and the cells of its grid.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CellScale {
    left_top: Point,
    cells_per_unit: f32,
}

impl CellScale {
    pub(super) fn new(left_top: Point, cells_per_unit: f32) -> Self {
        Self {
            left_top,
            cells_per_unit,
        }
    }

    pub(crate) fn to_cells(self, length: f32) -> f32 {
        length * self.cells_per_unit
    }

    pub(crate) fn point_from_cells(self, (x, y): Point) -> Point {
        (
            self.left_top.0 + x / self.cells_per_unit,
            self.left_top.1 + y / self.cells_per_unit,
        )
    }

    pub(super) fn point_to_cells(self, (x, y): Point) -> Point {
        (
            self.to_cells(x - self.left_top.0),
            self.to_cells(y - self.left_top.1),
        )
    }
}
