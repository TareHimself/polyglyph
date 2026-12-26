//! Shapes to draw text in, and a check that every pixel of the text is inside.

use std::f32::consts::TAU;

use polyglyph::{
    Canvas, Colors, DrawError, FitOptions, FontPack, Layout, Pixels, Region, TextArea, draw,
};

pub const SIDE: u16 = 200;

pub type Corners = Vec<(f32, f32)>;

pub fn rectangle(width: f32, height: f32) -> Corners {
    vec![(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)]
}

/// Points around the middle of a square, as far out as `reach` says for each one.
fn star(points: u8, reach: impl Fn(u8) -> f32) -> Corners {
    let middle = f32::from(SIDE) / 2.0;
    let point = |index| {
        let angle = f32::from(index) / f32::from(points) * TAU;
        let distance = middle * reach(index);
        (
            middle + distance * angle.cos(),
            middle + distance * angle.sin(),
        )
    };
    (0..points).map(point).collect()
}

pub fn oval() -> Corners {
    star(48, |_| 1.0)
}

pub fn shapes() -> [Corners; 4] {
    [
        oval(),
        star(24, |point| if point % 2 == 0 { 1.0 } else { 0.8 }),
        star(3, |_| 1.0),
        star(9, |point| [1.0, 0.6, 0.85][usize::from(point % 3)]),
    ]
}

fn draw_in(
    corners: &Corners,
    text: &str,
    font: &FontPack,
    options: FitOptions,
) -> (Result<Layout, DrawError>, Vec<u8>) {
    let area = usize::from(SIDE).pow(2);
    let (mut colors, mut mask) = (vec![0; area * 3], vec![0; area]);
    let side = SIDE.into();
    let mut canvas = Canvas::new(side, side, Pixels::Rgb, &mut colors, &mut mask, None).unwrap();
    let region = Region::from_polygon(corners).unwrap();
    let area = TextArea {
        region: &region,
        text,
        font,
        options,
        colors: Colors {
            text: [0; 3],
            outline: [255; 3],
        },
    };
    let result = draw(&mut canvas, &[area]).remove(0);
    (result, mask)
}

pub fn assert_draws_only_inside(
    corners: &Corners,
    text: &str,
    fonts: &FontPack,
    options: FitOptions,
) {
    let (result, mask) = draw_in(corners, text, fonts, options);
    let layout = result.unwrap();
    assert!(mask.contains(&255));
    let pixels = (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| (f32::from(x), f32::from(y))));
    for (_, (x, y)) in mask.iter().zip(pixels).filter(|(covered, _)| **covered > 3) {
        let mut samples = (0..25_u8).map(|at| {
            let step = |index: u8| f32::from(index) / 4.0;
            (x + step(at % 5), y + step(at / 5))
        });
        let is_inside = samples.any(|point| contains(corners, point));
        assert!(is_inside, "({x}, {y}) of {layout:?} in {corners:?}");
    }
}

fn contains(corners: &Corners, (x, y): (f32, f32)) -> bool {
    let ends = corners.iter().cycle().skip(1);
    let crossed = corners
        .iter()
        .zip(ends)
        .filter(|(a, b)| (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0));
    crossed.count() % 2 == 1
}
