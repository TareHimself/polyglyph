//! Compares text in rows with layouts and pixels that were saved before columns existed.
#![cfg(feature = "render")]

mod common;

use std::fmt::Write;

use common::{FONT, font, options, pack};
use polyglyph::{
    Canvas, Colors, FitOptions, HorizontalAlign, Layout, OutlineWidth, Pixels, Region, TextArea,
    VerticalAlign, draw,
};

const JAPANESE: &[u8] = include_bytes!("fonts/NotoSansJP-Cut.ttf");
const KOREAN: &[u8] = include_bytes!("fonts/NotoSansKR-Cut.ttf");
const SAVED_LAYOUTS: &str = include_str!("saved/rows.txt");
/// Four bytes per pixel: red, green, blue and coverage.
const SAVED_PIXELS: &[u8] = include_bytes!("saved/rows.rgba");
const WIDTH: u16 = 160;
const HEIGHT: u16 = 100;

fn drawn_page() -> (String, Vec<u8>) {
    let area = usize::from(WIDTH) * usize::from(HEIGHT);
    let (mut colors, mut mask) = (vec![0; area * 3], vec![0; area]);
    let (width, height) = (WIDTH.into(), HEIGHT.into());
    let pixels = Pixels::Rgb;
    let mut canvas = Canvas::new(width, height, pixels, &mut colors, &mut mask, None).unwrap();
    let (comic, mixed) = (font(), pack(&[FONT, KOREAN, JAPANESE]));
    let left = [(2.0, 50.0), (40.0, 2.0), (78.0, 50.0), (40.0, 98.0)];
    let right = [(82.0, 2.0), (158.0, 8.0), (150.0, 98.0), (86.0, 90.0)];
    let regions = [left, right].map(|corners| Region::from_polygon(&corners).unwrap());
    let outlined = FitOptions {
        vertical: VerticalAlign::Bottom,
        horizontal: HorizontalAlign::End,
        outline: OutlineWidth::percent(8.0).unwrap(),
        ..options(5.0, 40.0)
    };
    let texts = [
        ("UNBELIEVABLE news!? 12", &comic, options(5.0, 40.0)),
        ("「えっ、本当？」 안녕 100%", &mixed, outlined),
    ];
    let areas = regions.iter().zip(texts);
    let areas: Vec<TextArea> = areas
        .map(|(region, (text, font, options))| TextArea {
            region,
            text,
            font,
            options,
            colors: Colors {
                text: [200, 30, 20],
                outline: [250, 220, 40],
            },
        })
        .collect();
    let layouts = draw(&mut canvas, &areas).into_iter().map(Result::unwrap);
    let described = layouts.map(|layout| described(&layout)).collect();
    let pixels = colors.chunks(3).zip(&mask);
    let pixels = pixels.flat_map(|(color, &covered)| [color[0], color[1], color[2], covered]);
    (described, pixels.collect())
}

fn described(layout: &Layout) -> String {
    let mut text = format!("size {}\n", layout.size);
    for line in &layout.lines {
        writeln!(text, "line {}", line.text).unwrap();
        for glyph in &line.glyphs {
            writeln!(text, "{} {} {} {}", glyph.font, glyph.id, glyph.x, glyph.y).unwrap();
        }
    }
    text
}

#[test]
fn text_in_rows_has_the_same_layout_and_pixels_as_before() {
    let (layouts, pixels) = drawn_page();
    assert_eq!(
        layouts.lines().collect::<Vec<_>>(),
        SAVED_LAYOUTS.lines().collect::<Vec<_>>()
    );
    assert_eq!(pixels.len(), SAVED_PIXELS.len());
    let changed = pixels.iter().zip(SAVED_PIXELS).position(|(a, b)| a != b);
    assert_eq!(changed, None);
}
