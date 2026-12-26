//! Compares text without Arabic and Hebrew letters with layouts and pixels that were saved earlier: rows
//! before columns existed, and columns before right-to-left text existed.
#![cfg(feature = "render")]

mod common;

use std::fmt::Write;

use common::{FONT, font, options, pack};
use polyglyph::{
    Canvas, Colors, ColumnAlign, Direction, FitOptions, HorizontalAlign, Layout, OutlineWidth,
    Pixels, Region, TextArea, VerticalAlign, draw,
};

const JAPANESE: &[u8] = include_bytes!("fonts/NotoSansJP-Cut.ttf");
const KOREAN: &[u8] = include_bytes!("fonts/NotoSansKR-Cut.ttf");
/// Layouts, and pixels with four bytes each: red, green, blue and coverage.
type Page = (String, Vec<u8>);
const WIDTH: u16 = 160;
const HEIGHT: u16 = 100;

fn drawn_page(options: [FitOptions; 2]) -> Page {
    let area = usize::from(WIDTH) * usize::from(HEIGHT);
    let (mut colors, mut mask) = (vec![0; area * 3], vec![0; area]);
    let (width, height) = (WIDTH.into(), HEIGHT.into());
    let pixels = Pixels::Rgb;
    let mut canvas = Canvas::new(width, height, pixels, &mut colors, &mut mask, None).unwrap();
    let (comic, mixed) = (font(), pack(&[FONT, KOREAN, JAPANESE]));
    let left = [(2.0, 50.0), (40.0, 2.0), (78.0, 50.0), (40.0, 98.0)];
    let right = [(82.0, 2.0), (158.0, 8.0), (150.0, 98.0), (86.0, 90.0)];
    let regions = [left, right].map(|corners| Region::from_polygon(&corners).unwrap());
    let texts = [
        ("UNBELIEVABLE news!? 12", &comic),
        ("「えっ、本当？」 안녕 100%", &mixed),
    ];
    let areas = regions.iter().zip(texts).zip(options);
    let areas: Vec<TextArea> = areas
        .map(|((region, (text, font)), options)| TextArea {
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

fn outlined() -> FitOptions {
    FitOptions {
        vertical: VerticalAlign::Bottom,
        horizontal: HorizontalAlign::End,
        outline: OutlineWidth::percent(8.0).unwrap(),
        ..options(5.0, 40.0)
    }
}

fn assert_same(page: &Page, saved_layouts: &str, saved_pixels: &[u8]) {
    let (layouts, pixels) = page;
    assert_eq!(
        layouts.lines().collect::<Vec<_>>(),
        saved_layouts.lines().collect::<Vec<_>>()
    );
    assert_eq!(pixels.len(), saved_pixels.len());
    let changed = pixels.iter().zip(saved_pixels).position(|(a, b)| a != b);
    assert_eq!(changed, None);
}

#[test]
fn text_without_right_to_left_letters_has_the_same_layout_and_pixels_as_before() {
    assert_same(
        &drawn_page([options(5.0, 40.0), outlined()]),
        include_str!("saved/rows.txt"),
        include_bytes!("saved/rows.rgba"),
    );
    let in_columns = |options, align| FitOptions {
        direction: Direction::Columns(align),
        ..options
    };
    assert_same(
        &drawn_page([
            in_columns(options(5.0, 40.0), ColumnAlign::Separate),
            in_columns(outlined(), ColumnAlign::SameHeight),
        ]),
        include_str!("saved/columns.txt"),
        include_bytes!("saved/columns.rgba"),
    );
}
