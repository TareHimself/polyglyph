#![cfg(feature = "render")]

mod common;
mod curves;
mod letters;

use std::num::NonZeroUsize;

use common::{FONT, font, options};
use curves::Curves;
use letters::{around, letter_boxes, texts};
use polyglyph::{
    Canvas, CanvasError, Colors, DrawError, FitError, FitOptions, Font, HorizontalAlign, Layout,
    OutlineWidth, Pixels, Region, TextArea, ThreadPool, VerticalAlign, draw,
};

const WIDTH: u16 = 240;
const HEIGHT: u16 = 120;
const RED_ON_YELLOW: Colors = Colors {
    text: [200, 30, 20],
    outline: [250, 220, 40],
};
const BLUE_ON_WHITE: Colors = Colors {
    text: [20, 60, 210],
    outline: [255, 255, 255],
};

type Corners = [(f32, f32)];
const LEFT: &Corners = &[(4.0, 6.0), (116.0, 2.0), (110.0, 112.0), (10.0, 104.0)];
const RIGHT: &Corners = &[(180.0, 4.0), (236.0, 60.0), (180.0, 116.0), (124.0, 60.0)];
const ACROSS_BOTH: &Corners = &[(40.0, 30.0), (220.0, 30.0), (220.0, 90.0), (40.0, 90.0)];

#[derive(Clone)]
struct Views {
    pixels: Pixels,
    text: Vec<u8>,
    mask: Vec<u8>,
}

impl Views {
    fn empty(pixels: Pixels) -> Self {
        Self::filled(pixels, 0, 0)
    }

    fn filled(pixels: Pixels, text: u8, mask: u8) -> Self {
        let area = usize::from(WIDTH) * usize::from(HEIGHT);
        Self {
            pixels,
            text: vec![text; area * channels(pixels)],
            mask: vec![mask; area],
        }
    }

    fn draw(
        &mut self,
        areas: &[TextArea],
        pool: Option<&ThreadPool>,
    ) -> Vec<Result<Layout, DrawError>> {
        let (width, height) = (WIDTH.into(), HEIGHT.into());
        let (text, mask) = (&mut self.text, &mut self.mask);
        let mut canvas = Canvas::new(width, height, self.pixels, text, mask, pool).unwrap();
        draw(&mut canvas, areas)
    }

    fn colors(&self) -> impl Iterator<Item = &[u8]> {
        let pixels = self.text.chunks(channels(self.pixels));
        pixels.map(|pixel| &pixel[..3])
    }

    fn assert_same(&self, other: &Self) {
        let differs = |a: &[u8], b: &[u8]| a.iter().zip(b).position(|(a, b)| a != b);
        assert_eq!(differs(&self.text, &other.text), None);
        assert_eq!(differs(&self.mask, &other.mask), None);
    }

    fn over(&self, page: &[u8]) -> Vec<f32> {
        let colors = self.colors().zip(&self.mask).zip(page.chunks(3));
        colors
            .flat_map(|((color, &covered), page)| {
                let covered = f32::from(covered) / 255.0;
                let channels = color.iter().zip(page);
                channels.map(move |(&color, &page)| {
                    f32::from(page) * (1.0 - covered) + f32::from(color) * covered
                })
            })
            .collect()
    }
}

fn channels(pixels: Pixels) -> usize {
    match pixels {
        Pixels::Rgb => 3,
        Pixels::Rgba => 4,
    }
}

fn polygon(corners: &Corners) -> Region {
    Region::from_polygon(corners).unwrap()
}

fn outlined(percent: f32) -> FitOptions {
    FitOptions {
        outline: OutlineWidth::percent(percent).unwrap(),
        ..options(5.0, 60.0)
    }
}

fn area<'a>(
    region: &'a Region,
    text: &'a str,
    font: &'a Font,
    options: FitOptions,
) -> TextArea<'a> {
    TextArea {
        region,
        text,
        font,
        options,
        colors: RED_ON_YELLOW,
    }
}

fn pixel_centers() -> impl Iterator<Item = (f32, f32)> {
    let rows = (0..HEIGHT).map(|y| f32::from(y) + 0.5);
    rows.flat_map(|y| (0..WIDTH).map(move |x| (f32::from(x) + 0.5, y)))
}

#[test]
fn one_call_draws_every_text_and_its_coverage() {
    let (left, right, font, copy) = (polygon(LEFT), polygon(RIGHT), font(), font());
    let areas = [
        area(&left, "HELLO THERE", &font, outlined(10.0)),
        TextArea {
            colors: BLUE_ON_WHITE,
            ..area(&right, "YOU", &copy, options(5.0, 14.0))
        },
    ];
    let mut views = Views::empty(Pixels::Rgba);
    let results = views.draw(&areas, None);

    let layouts: Vec<&Layout> = results
        .iter()
        .map(|result| result.as_ref().unwrap())
        .collect();
    assert_eq!(texts(layouts[0]).join(" "), "HELLO THERE");
    assert_eq!(texts(layouts[1]), ["YOU"]);
    assert!(layouts[0].size > 14.0 && layouts[1].size <= 14.0);

    let mut full = [0; 3];
    for (((x, _), pixel), &covered) in pixel_centers().zip(views.text.chunks(4)).zip(&views.mask) {
        assert_eq!(pixel[3], covered);
        let color = &pixel[..3];
        if covered == 0 {
            assert_eq!(color, [0; 3]);
        } else if x > 120.0 {
            assert_eq!(color, BLUE_ON_WHITE.text);
            full[2] += u32::from(covered > 200);
        } else {
            let Colors { text, outline } = RED_ON_YELLOW;
            for ((&channel, text), outline) in color.iter().zip(text).zip(outline) {
                assert!((text.min(outline)..=text.max(outline)).contains(&channel));
            }
            full[0] += u32::from(covered == 255 && color == text);
            full[1] += u32::from(covered == 255 && color == outline);
        }
    }
    assert!(full.iter().all(|&pixels| pixels > 10), "{full:?}");
}

#[test]
fn letters_and_outlines_are_where_the_layout_says() {
    let (region, font) = (polygon(ACROSS_BOTH), font());
    for (percent, text) in [
        (0.0, "BOg &A"),
        (3.0, "BOg &A"),
        (12.0, "BOg &A"),
        (30.0, "Hi!. o:"),
        (100.0, "e."),
    ] {
        let black = Colors {
            text: [0; 3],
            outline: [255; 3],
        };
        let area = TextArea {
            colors: black,
            ..area(&region, text, &font, outlined(percent))
        };
        let mut views = Views::empty(Pixels::Rgb);
        let layout = views.draw(&[area], None).remove(0).unwrap();
        let curves = Curves::of(&layout);
        let width = layout.size * percent / 100.0;

        let (mut difference, mut growth) = (0.0, (0.0, 0.0));
        let drawn = pixel_centers().zip(views.colors()).zip(&views.mask);
        for (((x, y), color), &covered) in drawn {
            let covered = f32::from(covered) / 255.0;
            let letter = covered * (1.0 - f32::from(color[0]) / 255.0);
            let expected = curves.coverage((x, y), width);
            let off = (letter - expected.letter)
                .abs()
                .max((covered - expected.all).abs());
            assert!(off < 0.3, "{percent}%: {off} at {x},{y}");
            let deep_inside = width > 0.5 && curves.coverage((x, y), width - 0.5).all >= 1.0;
            assert!(
                !deep_inside || covered >= 1.0,
                "{percent}%: crack at {x},{y}"
            );
            difference += off;
            growth.0 += letter - expected.letter;
            growth.1 += covered - expected.all;
        }
        let covered: f32 = views
            .mask
            .iter()
            .map(|&covered| f32::from(covered) / 255.0)
            .sum();
        assert!(difference < covered * 0.04, "{percent}%: {difference}");
        let grown = growth.0.abs().max(growth.1.abs());
        assert!(grown < covered * 0.01, "{percent}%: {growth:?}");
    }
}

#[test]
fn letters_thinner_than_a_pixel_keep_their_outline() {
    let font = font();
    let options = FitOptions {
        outline: OutlineWidth::percent(50.0).unwrap(),
        ..options(2.0, 2.0)
    };
    for tenth in 0..10_u8 {
        let top = 20.0 + f32::from(tenth) / 10.0;
        let region = polygon(&[
            (20.0, top),
            (60.0, top),
            (60.0, top + 20.0),
            (20.0, top + 20.0),
        ]);
        let mut views = Views::empty(Pixels::Rgb);
        let results = views.draw(&[area(&region, "-", &font, options)], None);
        assert!(results[0].is_ok());
        assert!(views.mask.iter().any(|&covered| covered > 200), "{top}");
    }
}

#[test]
fn nothing_is_drawn_outside_the_shape_and_other_pixels_stay() {
    let ellipse = |x: f32, y: f32| ((x - 70.0) / 66.0).powi(2) + ((y - 60.0) / 55.0).powi(2) <= 1.0;
    let dented = |x: f32, y: f32| x < 230.0 && y > 5.0 && (x - 230.0).hypot(y - 60.0) > 50.0;
    let whole = |_: f32, _: f32| true;
    let shapes: [&dyn Fn(f32, f32) -> bool; 3] = [&ellipse, &dented, &whole];
    let font = font();
    for contains in shapes {
        let inside: Vec<u8> = pixel_centers()
            .map(|(x, y)| contains(x, y).into())
            .collect();
        let region = Region::from_mask(WIDTH.into(), HEIGHT.into(), &inside).unwrap();
        for (percent, vertical, horizontal) in [
            (0.0, VerticalAlign::Top, HorizontalAlign::Start),
            (9.0, VerticalAlign::Center, HorizontalAlign::Center),
            (9.0, VerticalAlign::Bottom, HorizontalAlign::End),
        ] {
            let options = FitOptions {
                vertical,
                horizontal,
                ..outlined(percent)
            };
            let area = area(&region, "We meet again, quietly.", &font, options);
            for pixels in [Pixels::Rgb, Pixels::Rgba] {
                let before = Views::filled(pixels, 77, 0);
                let mut views = before.clone();
                views.draw(&[area], None).remove(0).unwrap();
                let size = channels(pixels);
                let texts = views.text.chunks(size).zip(before.text.chunks(size));
                for (((text, old), &covered), &inside) in texts.zip(&views.mask).zip(&inside) {
                    assert!(inside == 1 || covered == 0);
                    assert!(covered > 0 || text == old);
                }
            }
        }
    }
}

#[test]
fn blending_the_views_looks_like_drawing_on_the_background() {
    let (left, across, font) = (polygon(LEFT), polygon(ACROSS_BOTH), font());
    let areas = [
        area(&left, "HELLO THERE", &font, outlined(8.0)),
        TextArea {
            colors: BLUE_ON_WHITE,
            ..area(&across, "OVER IT", &font, outlined(0.0))
        },
    ];
    let page: Vec<u8> = pixel_centers()
        .zip([0_u8, 90, 180, 255].into_iter().cycle())
        .flat_map(|((x, y), noise)| [noise, if x > y { 255 } else { 0 }, 128])
        .collect();
    let mut straight = Views {
        text: page.clone(),
        ..Views::filled(Pixels::Rgb, 0, 255)
    };
    assert!(straight.draw(&areas, None).iter().all(Result::is_ok));

    let [rgb, rgba] = [Pixels::Rgb, Pixels::Rgba].map(|pixels| {
        let mut views = Views::empty(pixels);
        assert!(views.draw(&areas, None).iter().all(Result::is_ok));
        for (blended, &straight) in views.over(&page).iter().zip(&straight.text) {
            assert!(
                (blended - f32::from(straight)).abs() <= 1.6,
                "{blended} {straight}"
            );
        }
        views
    });
    assert_eq!(rgb.mask, rgba.mask);
    assert!(rgb.colors().eq(rgba.colors()));

    let mut plain = Views::empty(Pixels::Rgb);
    plain.draw(&areas[1..], None).remove(0).unwrap();
    let edges: Vec<&[u8]> = plain
        .colors()
        .zip(&plain.mask)
        .filter(|(_, covered)| (1..255).contains(*covered))
        .map(|(color, _)| color)
        .collect();
    assert!(edges.len() > 100);
    assert!(edges.iter().all(|&color| color == BLUE_ON_WHITE.text));
}

#[test]
fn threads_and_separate_calls_give_the_same_pixels() {
    let (left, right, across, font) = (polygon(LEFT), polygon(RIGHT), polygon(ACROSS_BOTH), font());
    let areas = [
        area(&left, "HELLO THERE", &font, outlined(8.0)),
        TextArea {
            colors: BLUE_ON_WHITE,
            ..area(&across, "OVER IT ALL", &font, outlined(4.0))
        },
        area(&right, "YOU", &font, outlined(0.0)),
        area(&left, "ON TOP", &font, outlined(12.0)),
    ];
    for pixels in [Pixels::Rgb, Pixels::Rgba] {
        let mut expected = Views::empty(pixels);
        let results = expected.draw(&areas, None);
        let boxes = results
            .iter()
            .flatten()
            .map(|layout| around(&letter_boxes(layout)));
        let [first, second, ..] = boxes.collect::<Vec<_>>()[..] else {
            panic!("every text fits")
        };
        assert!(first.right > second.left && first.bottom > second.top);

        for threads in [1, 2, 7] {
            let pool = ThreadPool::new(NonZeroUsize::new(threads).unwrap()).unwrap();
            let mut views = Views::empty(pixels);
            assert_eq!(views.draw(&areas, Some(&pool)), results);
            views.assert_same(&expected);
        }
        let mut one_by_one = Views::empty(pixels);
        let mut reversed = Views::empty(pixels);
        for (area, last_first) in areas.iter().zip(areas.iter().rev()) {
            one_by_one.draw(&[*area], None).remove(0).unwrap();
            reversed.draw(&[*last_first], None).remove(0).unwrap();
        }
        one_by_one.assert_same(&expected);
        assert!(reversed.text != expected.text);
    }
}

/// Makes the curves of one letter unreadable. Its size in the font stays.
fn font_with_broken(letter: char) -> (Font, u32) {
    let mut bytes = FONT.to_vec();
    let short = |at: usize| u16::from_be_bytes([FONT[at], FONT[at + 1]]);
    let long = |at: usize| (usize::from(short(at)) << 16) + usize::from(short(at + 2));
    let table = |tag: &[u8]| {
        let records = (0..usize::from(short(4))).map(|record| 12 + 16 * record);
        let mut named = records.filter(|&at| &FONT[at..at + 4] == tag);
        long(named.next().unwrap() + 8)
    };
    let face = harfrust::Font::new(FONT, 0).unwrap();
    let id = face.charmap().map_unicode(letter).unwrap().to_u32();
    let index = usize::try_from(id).unwrap();
    let offset = if short(table(b"head") + 50) == 0 {
        2 * usize::from(short(table(b"loca") + 2 * index))
    } else {
        long(table(b"loca") + 4 * index)
    };
    let first_contour_end = table(b"glyf") + offset + 10;
    bytes[first_contour_end..first_contour_end + 2].fill(0xFF);
    (Font::from_bytes(bytes, 0).unwrap(), id)
}

#[test]
fn a_text_that_cannot_be_drawn_says_why_and_the_others_are_drawn() {
    let (left, right, font) = (polygon(LEFT), polygon(RIGHT), font());
    let (broken, glyph) = font_with_broken('Q');
    let outside = [(-60.0, 10.0), (60.0, -30.0), (300.0, 50.0), (200.0, 190.0)];
    let past_each_side = outside
        .map(|(x, y)| polygon(&[(x, y), (x + 50.0, y), (x + 50.0, y + 40.0), (x, y + 40.0)]));
    let good = [
        area(&left, "HELLO", &font, outlined(5.0)),
        area(&right, "YOU", &font, outlined(0.0)),
    ];
    let unfit = area(&right, "MUCH TOO LONG FOR THIS", &font, options(40.0, 50.0));
    let unreadable = area(&left, "QUIET", &broken, outlined(5.0));
    let mut areas = vec![good[0], unfit, unreadable];
    areas.extend(
        past_each_side
            .iter()
            .map(|region| area(region, "OUT", &font, outlined(0.0))),
    );
    let huge = polygon(&[(0.0, 0.0), (9e8, 0.0), (9e8, 9e8), (0.0, 9e8)]);
    let huge_options = FitOptions {
        outline: OutlineWidth::percent(50.0).unwrap(),
        ..options(5.0, 1e9)
    };
    areas.push(area(&huge, "HUGE", &font, huge_options));
    areas.push(good[1]);

    let (mut views, mut expected) = (Views::empty(Pixels::Rgba), Views::empty(Pixels::Rgba));
    let results = views.draw(&areas, None);
    let layouts = expected.draw(&good, None);
    assert!(layouts.iter().all(Result::is_ok));
    let mut reasons = vec![
        layouts[0].clone(),
        Err(DrawError::Fit(FitError::TooLongAtMinSize)),
        Err(DrawError::UnreadableGlyph(glyph)),
    ];
    reasons.extend([const { Err(DrawError::OutsideCanvas) }; 5]);
    reasons.push(layouts[1].clone());
    assert_eq!(results, reasons);
    views.assert_same(&expected);
    views_of_the_wrong_size_are_refused();
}

fn views_of_the_wrong_size_are_refused() {
    let refused = |pixels, text: usize, mask: usize| {
        let (mut text, mut mask) = (vec![0; text], vec![0; mask]);
        Canvas::new(5, 4, pixels, &mut text, &mut mask, None).err()
    };
    let wrong = |expected, actual| Some(CanvasError::WrongLength { expected, actual });
    assert_eq!(refused(Pixels::Rgb, 60, 20), None);
    assert_eq!(refused(Pixels::Rgba, 80, 20), None);
    assert_eq!(refused(Pixels::Rgba, 60, 20), wrong(80, 60));
    assert_eq!(refused(Pixels::Rgb, 80, 20), wrong(60, 80));
    assert_eq!(refused(Pixels::Rgb, 60, 60), wrong(20, 60));
}
