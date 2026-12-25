use super::RegionError;
use super::cells::coordinate;
use super::scale::CellScale;

const FARTHEST: f32 = 1_000_000_000.0;
const SHORTEST_SIDE: f32 = 0.000_001;
/// A share of the longest side. Below it, a gap between two edges can come from rounding.
const NARROWEST_INSIDE: f32 = 0.000_001;

pub(super) type Point = (f32, f32);

/// A straight piece of the outline.
#[derive(Debug, Clone, Copy)]
pub(super) struct Edge {
    pub(super) upper: Point,
    pub(super) lower: Point,
}

/// The border of a shape, holes and separate parts included. A point is inside when a line from it
/// to the far left crosses an odd number of edges.
#[derive(Debug, Clone)]
pub(super) struct Outline {
    edges: Vec<Edge>,
    left_top: Point,
    right_bottom: Point,
}

impl Edge {
    fn new(a: Point, b: Point) -> Self {
        let (upper, lower) = if a.1 <= b.1 { (a, b) } else { (b, a) };
        Self { upper, lower }
    }

    pub(super) fn x_at(&self, y: f32) -> f32 {
        let share = (y - self.upper.1) / (self.lower.1 - self.upper.1);
        self.upper.0 + (self.lower.0 - self.upper.0) * share
    }
}

impl Outline {
    pub(super) fn of_polygon(points: &[Point]) -> Result<Self, RegionError> {
        if points.len() < 3 {
            return Err(RegionError::TooFewPoints);
        }
        let in_range = |value: f32| (-FARTHEST..=FARTHEST).contains(&value);
        if !points.iter().all(|&(x, y)| in_range(x) && in_range(y)) {
            return Err(RegionError::PointOutOfRange);
        }
        let ends = points.iter().cycle().skip(1);
        let outline = Self::new(points.iter().zip(ends).map(|(&a, &b)| Edge::new(a, b)))?;
        if outline.has_inside() {
            Ok(outline)
        } else {
            Err(RegionError::Empty)
        }
    }

    /// Between two neighbouring corner heights the edges are straight, so nothing is inside only
    /// when they lie on each other in pairs.
    fn has_inside(&self) -> bool {
        let corners = self.edges.iter().flat_map(|edge| [edge.upper, edge.lower]);
        let mut heights: Vec<f32> = corners.map(|(_, y)| y).collect();
        heights.sort_by(f32::total_cmp);
        heights.dedup();
        let narrowest = NARROWEST_INSIDE * self.longest_side();
        heights.array_windows().any(|&[top, bottom]| {
            let crosses = |edge: &&Edge| edge.upper.1 <= top && bottom <= edge.lower.1;
            let crossing = self.edges.iter().filter(crosses);
            let mut ends: Vec<Point> = crossing
                .map(|edge| (edge.x_at(top), edge.x_at(bottom)))
                .collect();
            ends.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
            let pairs = ends.as_chunks().0;
            pairs
                .iter()
                .any(|[a, b]| (a.0 - b.0).abs().max((a.1 - b.1).abs()) > narrowest)
        })
    }

    /// Follows the exact edges of the pixels that are not 0.
    pub(super) fn of_mask(width: usize, pixels: &[u8]) -> Result<Self, RegionError> {
        let outside = vec![0; width];
        let rows = || pixels.chunks_exact(width.max(1));
        let above = std::iter::once(outside.as_slice()).chain(rows());
        let below = rows().chain([outside.as_slice()]);
        let across = above
            .zip(below)
            .enumerate()
            .flat_map(|(y, (above, below))| edges_between(coordinate(y), above, below));
        let down = rows()
            .enumerate()
            .flat_map(|(y, row)| edges_beside(coordinate(y), row));
        Self::new(across.chain(down))
    }

    fn new(edges: impl Iterator<Item = Edge>) -> Result<Self, RegionError> {
        let edges: Vec<Edge> = edges.collect();
        let points = || edges.iter().flat_map(|edge| [edge.upper, edge.lower]);
        let left_top = points().reduce(|a, b| (a.0.min(b.0), a.1.min(b.1)));
        let right_bottom = points().reduce(|a, b| (a.0.max(b.0), a.1.max(b.1)));
        let (left_top, right_bottom) = left_top.zip(right_bottom).ok_or(RegionError::Empty)?;
        let (width, height) = (right_bottom.0 - left_top.0, right_bottom.1 - left_top.1);
        if width.min(height) <= 0.0 || width.max(height) < SHORTEST_SIDE {
            return Err(RegionError::Empty);
        }
        if width.max(height) > FARTHEST {
            return Err(RegionError::PointOutOfRange);
        }
        Ok(Self {
            edges,
            left_top,
            right_bottom,
        })
    }

    /// Every point (x, y) becomes (y, -x).
    pub(super) fn turned_left(&self) -> Self {
        let turned = |(x, y): Point| (y, -x);
        let edges = self.edges.iter();
        Self {
            edges: edges
                .map(|edge| Edge::new(turned(edge.upper), turned(edge.lower)))
                .collect(),
            left_top: (self.left_top.1, -self.right_bottom.0),
            right_bottom: (self.right_bottom.1, -self.left_top.0),
        }
    }

    /// The scale that makes the longest side `resolution` cells long.
    pub(super) fn cell_scale(&self, resolution: f32) -> CellScale {
        CellScale::new(self.left_top, resolution / self.longest_side())
    }

    fn longest_side(&self) -> f32 {
        let width = self.right_bottom.0 - self.left_top.0;
        let height = self.right_bottom.1 - self.left_top.1;
        width.max(height)
    }

    pub(super) fn edges_in_cells(&self, scale: &CellScale) -> Vec<Edge> {
        let to_cells = |edge: &Edge| Edge {
            upper: scale.point_to_cells(edge.upper),
            lower: scale.point_to_cells(edge.lower),
        };
        self.edges.iter().map(to_cells).collect()
    }

    pub(super) fn far_corner_in_cells(&self, scale: &CellScale) -> Point {
        scale.point_to_cells(self.right_bottom)
    }
}

/// The edges between two rows of pixels, at height `y`.
fn edges_between(y: f32, above: &[u8], below: &[u8]) -> Vec<Edge> {
    let differs: Vec<bool> = above
        .iter()
        .zip(below)
        .map(|(&above, &below)| (above != 0) != (below != 0))
        .collect();
    set_runs(&differs)
        .map(|(start, end)| Edge::new((start, y), (end, y)))
        .collect()
}

/// The edges at the left and right of every run of pixels in the row that starts at height `y`.
fn edges_beside(y: f32, row: &[u8]) -> Vec<Edge> {
    let inside: Vec<bool> = row.iter().map(|&pixel| pixel != 0).collect();
    set_runs(&inside)
        .flat_map(|(start, end)| [start, end])
        .map(|x| Edge::new((x, y), (x, y + 1.0)))
        .collect()
}

fn set_runs(cells: &[bool]) -> impl Iterator<Item = (f32, f32)> {
    let runs = cells.chunk_by(|a, b| a == b).scan(0, |end, run| {
        let start = *end;
        *end += run.len();
        Some((run[0], (coordinate(start), coordinate(*end))))
    });
    runs.filter(|(is_set, _)| *is_set).map(|(_, run)| run)
}
