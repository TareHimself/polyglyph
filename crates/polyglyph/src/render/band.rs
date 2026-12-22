use tiny_skia::{Path, PathBuilder, PathSegment, Point};

/// In pixels, finer than the four samples across each pixel.
const LARGEST_ERROR: f32 = 1.0 / 16.0;

/// Everything within `width` of the edge of `letter`.
///
/// It is a strip along each short piece of the edge and a fan around each corner. They all turn the
/// same way, so where they overlap they never cancel out. The stroke of a whole curve does that when
/// the curve is tighter than `width`.
pub(super) fn band_around(letter: &Path, width: f32) -> Option<Path> {
    let mut band = PathBuilder::new();
    for contour in flat_contours(letter) {
        let ends = contour.iter().cycle().skip(1);
        let pieces: Vec<Piece> = contour
            .iter()
            .zip(ends)
            .filter_map(|(&from, &to)| Piece::new(from, to))
            .collect();
        let next_pieces = pieces.iter().cycle().skip(1);
        for (piece, next) in pieces.iter().zip(next_pieces) {
            add_polygon(&mut band, piece.strip(width));
            add_polygon(&mut band, piece.fan_to(next, width));
        }
    }
    band.finish()
}

struct Piece {
    from: Point,
    to: Point,
    direction: Point,
}

impl Piece {
    fn new(from: Point, to: Point) -> Option<Self> {
        let mut direction = to - from;
        direction.normalize().then_some(Self {
            from,
            to,
            direction,
        })
    }

    /// It has the same edges as the fans beside it, so rounding leaves no crack between them.
    fn strip(&self, width: f32) -> impl Iterator<Item = Point> {
        let side = Point::from_xy(-self.direction.y * width, self.direction.x * width);
        [
            self.from,
            self.from + side,
            self.to + side,
            self.to,
            self.to - side,
            self.from - side,
        ]
        .into_iter()
    }

    /// Fills the gap that two strips leave on the outer side of the corner between them.
    fn fan_to(&self, next: &Self, width: f32) -> impl Iterator<Item = Point> {
        let turn = self.direction.cross(next.direction);
        let angle = turn.atan2(self.direction.dot(next.direction));
        let (first, last) = if angle > 0.0 {
            (next.direction, self.direction)
        } else {
            (self.direction, next.direction)
        };
        let outward = if angle > 0.0 { width } else { -width };
        let steps = fan_steps(angle.abs(), width);
        let step = -angle.abs() / f32::from(steps);
        let between = (1..steps).map(move |index| rotated(first, step * f32::from(index)));
        let directions = std::iter::once(first).chain(between).chain([last]);
        let corner = self.to;
        let arc = directions.map(move |direction| {
            corner + Point::from_xy(direction.y * outward, -direction.x * outward)
        });
        std::iter::once(corner).chain(arc)
    }
}

fn fan_steps(angle: f32, width: f32) -> u16 {
    let largest_step = 2.0 * (1.0 - LARGEST_ERROR / width).max(0.0).acos();
    whole_count(angle / largest_step)
}

fn rotated(direction: Point, angle: f32) -> Point {
    let (sin, cos) = angle.sin_cos();
    Point::from_xy(
        direction.x * cos - direction.y * sin,
        direction.x * sin + direction.y * cos,
    )
}

fn add_polygon(path: &mut PathBuilder, mut corners: impl Iterator<Item = Point>) {
    if let Some(start) = corners.next() {
        path.move_to(start.x, start.y);
        corners.for_each(|corner| path.line_to(corner.x, corner.y));
        path.close();
    }
}

fn flat_contours(letter: &Path) -> Vec<Vec<Point>> {
    let mut contours: Vec<Vec<Point>> = Vec::new();
    let mut at = Point::zero();
    for segment in letter.segments() {
        if let PathSegment::MoveTo(start) = segment {
            contours.push(vec![start]);
            at = start;
        } else if let Some(contour) = contours.last_mut() {
            contour.extend(flat_points(at, segment));
            at = contour.last().copied().unwrap_or(at);
        }
    }
    contours
}

/// The points after `at`, close enough together that straight lines between them follow the curve.
fn flat_points(at: Point, segment: PathSegment) -> Vec<Point> {
    match segment {
        PathSegment::MoveTo(_) | PathSegment::Close => Vec::new(),
        PathSegment::LineTo(to) => vec![to],
        PathSegment::QuadTo(control, to) => {
            let bend = second_difference(at, control, to);
            points_on_curve(bend / 4.0, |t| {
                mix(mix(at, control, t), mix(control, to, t), t)
            })
        }
        PathSegment::CubicTo(first, second, to) => {
            let bend =
                second_difference(at, first, second).max(second_difference(first, second, to));
            points_on_curve(bend * 0.75, |t| {
                let middle = mix(first, second, t);
                let before = mix(mix(at, first, t), middle, t);
                let after = mix(middle, mix(second, to, t), t);
                mix(before, after, t)
            })
        }
    }
}

/// `error` is how far the curve is from a single straight line, at most.
fn points_on_curve(error: f32, point_at: impl Fn(f32) -> Point) -> Vec<Point> {
    let count = whole_count((error / LARGEST_ERROR).sqrt());
    (1..=count)
        .map(|step| point_at(f32::from(step) / f32::from(count)))
        .collect()
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the cast saturates, and that many steps are enough for any canvas"
)]
fn whole_count(steps: f32) -> u16 {
    steps.ceil().max(1.0) as u16
}

fn second_difference(a: Point, b: Point, c: Point) -> f32 {
    (a.x - 2.0 * b.x + c.x).hypot(a.y - 2.0 * b.y + c.y)
}

fn mix(a: Point, b: Point, t: f32) -> Point {
    Point::from_xy(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
}
