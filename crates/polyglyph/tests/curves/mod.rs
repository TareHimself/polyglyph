//! Measures coverage straight from the curves in the font, without Polyglyph's drawing code.

use harfrust::font::glyph::outline::{DrawMemory, DrawOptions, PathElement};
use polyglyph::Layout;

use crate::common::FONT;

const STEPS: u8 = 8;
const SAMPLES: u8 = 6;

type Point = (f32, f32);

pub struct Curves {
    glyphs: Vec<Vec<(Point, Point)>>,
}

pub struct Coverage {
    pub letter: f32,
    pub all: f32,
}

impl Curves {
    pub fn of(layout: &Layout) -> Self {
        let face = harfrust::Font::new(FONT, 0).unwrap();
        let scale = layout.size / f32::from(face.units_per_em());
        let glyphs = layout.lines.iter().flat_map(|line| &line.glyphs);
        let glyphs = glyphs.map(|glyph| {
            let outline = face.outline_glyphs().get(harfrust::GlyphId::new(glyph.id));
            let mut contours = Vec::new();
            let options = DrawOptions::new();
            let outline = outline.unwrap();
            outline
                .draw(&options, DrawMemory::Scratch, &mut contours)
                .unwrap();
            edges(&contours, |(x, y)| {
                (glyph.x + x * scale, glyph.y - y * scale)
            })
        });
        Self {
            glyphs: glyphs.collect(),
        }
    }

    /// The share of the pixel around `middle` that the letters cover, and with `outline` around them.
    pub fn coverage(&self, middle: Point, outline: f32) -> Coverage {
        let near: Vec<_> = self
            .glyphs
            .iter()
            .filter(|edges| {
                edges
                    .iter()
                    .any(|&edge| distance(middle, edge) < outline + 1.0)
                    || winding(middle, edges) != 0
            })
            .collect();
        let offsets = (0..SAMPLES).map(|i| (f32::from(i) + 0.5) / f32::from(SAMPLES) - 0.5);
        let (mut letter, mut all) = (0.0, 0.0);
        for (dx, dy) in offsets
            .clone()
            .flat_map(|dy| offsets.clone().map(move |dx| (dx, dy)))
        {
            let point = (middle.0 + dx, middle.1 + dy);
            let in_letter = near.iter().any(|edges| winding(point, edges) != 0);
            let in_outline = || {
                let mut edges = near.iter().flat_map(|edges| edges.iter());
                edges.any(|&edge| distance(point, edge) < outline)
            };
            letter += f32::from(u8::from(in_letter));
            all += f32::from(u8::from(in_letter || in_outline()));
        }
        let samples = f32::from(SAMPLES).powi(2);
        Coverage {
            letter: letter / samples,
            all: all / samples,
        }
    }
}

fn edges(contours: &[PathElement], place: impl Fn(Point) -> Point) -> Vec<(Point, Point)> {
    let mut edges = Vec::new();
    let (mut start, mut at) = ((0.0, 0.0), (0.0, 0.0));
    let mut line_to = |from: Point, to: Point| edges.push((place(from), place(to)));
    for contour in contours {
        match *contour {
            PathElement::MoveTo { x, y } => {
                start = (x, y);
                at = start;
            }
            PathElement::LineTo { x, y } => {
                line_to(at, (x, y));
                at = (x, y);
            }
            PathElement::QuadTo { cx0, cy0, x, y } => {
                let from = at;
                for step in 1..=STEPS {
                    let t = f32::from(step) / f32::from(STEPS);
                    let mix = |a: f32, b: f32, c: f32| {
                        a * (1.0 - t).powi(2) + 2.0 * b * t * (1.0 - t) + c * t * t
                    };
                    let next = (mix(from.0, cx0, x), mix(from.1, cy0, y));
                    line_to(at, next);
                    at = next;
                }
            }
            PathElement::CurveTo { .. } => panic!("the test font has no cubic curves"),
            PathElement::Close => {
                line_to(at, start);
                at = start;
            }
        }
    }
    edges
}

fn winding((x, y): Point, edges: &[(Point, Point)]) -> i32 {
    let crossed = edges
        .iter()
        .filter(|(a, b)| (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0));
    crossed.map(|(a, b)| if b.1 > a.1 { 1 } else { -1 }).sum()
}

fn distance((x, y): Point, (a, b): (Point, Point)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let along = if length > 0.0 {
        (((x - a.0) * dx + (y - a.1) * dy) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (x - a.0 - along * dx).hypot(y - a.1 - along * dy)
}
