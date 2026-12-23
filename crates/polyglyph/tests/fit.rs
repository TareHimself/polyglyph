mod common;
mod letters;

use common::{FONT, font, options};
use letters::{Rect, around, letter_boxes, texts};
use polyglyph::{
    Distance, FitError, FitOptions, Font, FontError, HorizontalAlign, Layout, OutlineWidth, Region,
    RegionError, Resolution, SizeHit, SizeRange, Tolerance, VerticalAlign, fit,
};

const SPEECH: &str = "I never thought we would meet again, not after everything that happened.";
const SIDE: u8 = 200;

struct Shape {
    name: &'static str,
    contains: fn(f32, f32) -> bool,
}

const SHAPES: [Shape; 7] = [
    Shape {
        name: "rectangle",
        contains: |x, y| (20.0..180.0).contains(&x) && (40.0..160.0).contains(&y),
    },
    Shape {
        name: "ellipse",
        contains: |x, y| ((x - 100.0) / 95.0).powi(2) + ((y - 100.0) / 70.0).powi(2) <= 1.0,
    },
    Shape {
        name: "slanted",
        contains: |x, y| {
            (40.0..160.0).contains(&y) && (0.0..120.0).contains(&(x - (160.0 - y) / 2.0))
        },
    },
    Shape {
        name: "dented",
        contains: |x, y| {
            (10.0..190.0).contains(&x)
                && (10.0..190.0).contains(&y)
                && (x - 190.0).hypot(y - 100.0) > 60.0
        },
    },
    Shape {
        name: "with a hole",
        contains: |x, y| {
            (5.0..195.0).contains(&x)
                && (5.0..195.0).contains(&y)
                && (x - 60.0).hypot(y - 90.0) > 12.0
        },
    },
    Shape {
        name: "in separate parts",
        contains: |x, y| {
            (x - 95.0).hypot(y - 60.0) <= 55.0
                || ((20.0..180.0).contains(&x) && (130.0..190.0).contains(&y))
        },
    },
    Shape {
        name: "with a tail",
        contains: |x, y| {
            (x - 100.0).hypot(y - 70.0) <= 65.0
                || ((120.0..195.0).contains(&y) && (x - 100.0 - (y - 120.0) / 2.0).abs() < 4.0)
        },
    },
];

const WIDER_AT_THE_TOP: Shape = Shape {
    name: "wider at the top",
    contains: |x, y| (20.0..145.0).contains(&y) && (x - 100.0).abs() < 35.5 - (y - 20.0) / 40.0,
};

const HOURGLASS: Shape = Shape {
    name: "hourglass",
    contains: |x, y| {
        (10.0..190.0).contains(&y) && (x - 100.0).abs() < 15.0 + (y - 100.0).abs() * 0.8
    },
};

const TRIANGLE: Shape = Shape {
    name: "triangle",
    contains: |x, y| (x - 100.0).abs() < (200.0 - y) / 2.0,
};

fn mask(contains: impl Fn(f32, f32) -> bool) -> Vec<u8> {
    (0..SIDE)
        .flat_map(|y| (0..SIDE).map(move |x| (f32::from(x) + 0.5, f32::from(y) + 0.5)))
        .map(|(x, y)| u8::from(contains(x, y)))
        .collect()
}

fn region(pixels: &[u8]) -> Region {
    Region::from_mask(SIDE.into(), SIDE.into(), pixels).unwrap()
}

fn rectangle(width: f32, height: f32) -> Region {
    Region::from_polygon(&[(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)]).unwrap()
}

fn aligned(vertical: VerticalAlign, options: FitOptions) -> FitOptions {
    FitOptions {
        vertical,
        ..options
    }
}

fn middle_of_area(pixels: &[u8]) -> f32 {
    let inside = pixels.iter().enumerate().filter(|(_, inside)| **inside > 0);
    let rows: Vec<usize> = inside.map(|(index, _)| index / usize::from(SIDE)).collect();
    f32::from(u8::try_from(rows[rows.len() / 2]).unwrap()) + 0.5
}

/// From the middle of the block of lines to the middle of the area of the shape.
fn distance_from_middle(pixels: &[u8], layout: &Layout) -> f32 {
    let glyphs = layout.lines.iter().flat_map(|line| &line.glyphs);
    let from_baseline = glyphs
        .zip(letter_boxes(layout, &[FONT]))
        .map(|(glyph, letter)| Rect {
            top: letter.top - glyph.y,
            bottom: letter.bottom - glyph.y,
            ..letter
        });
    let ink = around(&from_baseline.collect::<Vec<_>>());
    let baseline = |line: &polyglyph::Line| line.glyphs[0].y;
    let first = baseline(layout.lines.first().unwrap());
    let last = baseline(layout.lines.last().unwrap());
    (f32::midpoint(first + ink.top, last + ink.bottom) - middle_of_area(pixels)).abs()
}

/// The middle of the shape is only known to the pixel.
const PIXEL: f32 = 1.0;

fn assert_close_to_middle(shape: &Shape, layout: &Layout) {
    let distance = distance_from_middle(&mask(shape.contains), layout);
    assert!(
        distance <= layout.size / 2.0 + PIXEL,
        "{}: {distance} at size {}",
        shape.name,
        layout.size
    );
}

fn distance_to_pixel(letter: Rect, x: u8, y: u8) -> f32 {
    let (x, y) = (f32::from(x), f32::from(y));
    let across = (x - letter.right).max(letter.left - x - 1.0).max(0.0);
    let down = (y - letter.bottom).max(letter.top - y - 1.0).max(0.0);
    across.hypot(down)
}

fn overlaps_pixel(letter: Rect, x: u8, y: u8) -> bool {
    let (x, y) = (f32::from(x), f32::from(y));
    let slack = 0.01;
    letter.left + slack < x + 1.0
        && letter.right - slack > x
        && letter.top + slack < y + 1.0
        && letter.bottom - slack > y
}

fn assert_clear_of_outside(name: &str, pixels: &[u8], letters: &[Rect], inset: f32) {
    let positions = (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| (x, y)));
    for ((x, y), _) in positions.zip(pixels).filter(|(_, inside)| **inside == 0) {
        for &letter in letters {
            assert!(
                !overlaps_pixel(letter, x, y) && distance_to_pixel(letter, x, y) >= inset - 0.01,
                "{name}: {letter:?} is too close to pixel {x},{y}"
            );
        }
    }
}

#[test]
fn a_mask_or_polygon_gives_a_size_and_letter_positions() {
    let from_mask = region(&mask(|x, y| x < 160.0 && y < 90.0));
    for region in [from_mask, rectangle(160.0, 90.0)] {
        let layout = fit(&region, "HELLO THERE", &font(), &options(5.0, 30.0)).unwrap();

        assert!((5.0..=30.0).contains(&layout.size));
        assert_eq!(texts(&layout).join(" "), "HELLO THERE");
        let letters = layout.lines.iter().map(|line| line.glyphs.len());
        assert_eq!(letters.sum::<usize>(), "HELLOTHERE".len());
        for line in &layout.lines {
            assert!(line.glyphs.is_sorted_by(|a, b| a.x < b.x));
        }
    }
}

fn with_outline(letters: &[Rect], width: f32) -> Vec<Rect> {
    let grown = |letter: &Rect| Rect {
        left: letter.left - width,
        right: letter.right + width,
        top: letter.top - width,
        bottom: letter.bottom + width,
    };
    letters.iter().map(grown).collect()
}

fn roomy_options(inset: f32, outline: f32, cells: u16) -> FitOptions {
    FitOptions {
        inset: Distance::new(inset).unwrap(),
        outline: OutlineWidth::percent(outline).unwrap(),
        resolution: Resolution::new(cells).unwrap(),
        ..options(5.0, 40.0)
    }
}

#[test]
fn letters_stay_inside_every_shape_and_keep_the_inset() {
    for shape in &SHAPES {
        assert_letters_keep_the_inset(shape, SPEECH);
    }
    letters_stay_inside_polygons();
}

#[test]
fn text_made_smaller_for_the_middle_stays_inside_and_keeps_the_inset() {
    let [.., in_separate_parts, _] = SHAPES;
    for (shape, text) in [
        (WIDER_AT_THE_TOP, "What?!"),
        (HOURGLASS, "HELLO THERE"),
        (in_separate_parts, SPEECH),
    ] {
        let size = |vertical| {
            let options = aligned(vertical, options(5.0, 40.0));
            let layout = fit(&region(&mask(shape.contains)), text, &font(), &options);
            layout.unwrap().size
        };
        assert!(size(VerticalAlign::Center) < size(VerticalAlign::Top));
        assert_letters_keep_the_inset(&shape, text);
    }
}

fn assert_letters_keep_the_inset(shape: &Shape, text: &str) {
    let pixels = mask(shape.contains);
    for (inset, outline, cells) in [
        (0.0, 0.0, 256),
        (3.5, 0.0, 256),
        (0.0, 10.0, 256),
        (3.0, 8.0, 100),
        (8.0, 0.0, 512),
    ] {
        let options = roomy_options(inset, outline, cells);
        let layout = fit(&region(&pixels), text, &font(), &options).unwrap();
        let letters = with_outline(
            &letter_boxes(&layout, &[FONT]),
            layout.size * outline / 100.0,
        );
        let drawn = around(&letters);
        let nearest_side = drawn.left.min(drawn.top);
        let farthest_side = drawn.right.max(drawn.bottom);
        assert!(nearest_side >= inset - 0.01 && farthest_side <= f32::from(SIDE) - inset + 0.01);
        assert_clear_of_outside(shape.name, &pixels, &letters, inset);
    }
}

const SLANTED: [(f32, f32); 4] = [(60.0, -40.0), (200.0, -40.0), (140.0, 110.0), (0.0, 110.0)];
const DENTED: [(f32, f32); 6] = [
    (0.0, 0.0),
    (100.0, 45.0),
    (200.0, 0.0),
    (200.0, 160.0),
    (110.0, 120.0),
    (0.0, 160.0),
];

fn points_along(corners: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let ends = corners.iter().cycle().skip(1);
    let edges = corners.iter().zip(ends);
    edges
        .flat_map(|(a, b)| {
            let shares = (0_u16..1000).map(|step| f32::from(step) / 1000.0);
            shares.map(|share| (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share))
        })
        .collect()
}

fn is_inside(corners: &[(f32, f32)], (x, y): (f32, f32)) -> bool {
    let ends = corners.iter().cycle().skip(1);
    let crossed = corners
        .iter()
        .zip(ends)
        .filter(|(a, b)| (a.1 > y) != (b.1 > y) && x > a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0));
    crossed.count() % 2 == 1
}

fn letters_stay_inside_polygons() {
    for corners in [&SLANTED[..], &DENTED[..]] {
        for (inset, outline, cells) in [(0.0, 0.0, 64), (3.0, 8.0, 256)] {
            let region = Region::from_polygon(corners).unwrap();
            let options = roomy_options(inset, outline, cells);
            let layout = fit(&region, SPEECH, &font(), &options).unwrap();
            let letters = with_outline(
                &letter_boxes(&layout, &[FONT]),
                layout.size * outline / 100.0,
            );
            for letter in &letters {
                let middle = (
                    f32::midpoint(letter.left, letter.right),
                    f32::midpoint(letter.top, letter.bottom),
                );
                assert!(is_inside(corners, middle), "{letter:?}");
            }
            for (x, y) in points_along(corners) {
                for letter in &letters {
                    let across = (x - letter.right).max(letter.left - x).max(0.0);
                    let down = (y - letter.bottom).max(letter.top - y).max(0.0);
                    let distance = across.hypot(down);
                    assert!(distance > 0.0 && distance >= inset - 0.01, "{letter:?}");
                }
            }
        }
    }
}

#[test]
fn an_outline_moves_lines_apart_by_twice_its_width() {
    let region = rectangle(45.0, 200.0);
    let baselines = |outline| {
        let options = FitOptions {
            outline: OutlineWidth::percent(outline).unwrap(),
            resolution: Resolution::new(2000).unwrap(),
            ..options(20.0, 20.0)
        };
        let layout = fit(&region, "gj HT", &font(), &options).unwrap();
        assert_eq!(texts(&layout), ["gj", "HT"]);
        layout.lines[1].glyphs[0].y - layout.lines[0].glyphs[0].y
    };
    let moved = baselines(10.0) - baselines(0.0);
    assert!((moved - 4.0).abs() < 0.11, "{moved}");
}

#[test]
fn a_tail_does_not_pull_the_text_out_of_the_middle() {
    let bubble = |x: f32, y: f32| (x - 100.0).hypot(y - 70.0) <= 65.0;
    let [.., with_tail] = &SHAPES;
    let drawn = |pixels: &[u8]| {
        let layout = fit(&region(pixels), "WHAT NOW", &font(), &options(12.0, 24.0)).unwrap();
        around(&letter_boxes(&layout, &[FONT]))
    };
    let (plain, tailed) = (drawn(&mask(bubble)), drawn(&mask(with_tail.contains)));
    assert!((plain.top - tailed.top).abs() < 4.0, "{plain:?} {tailed:?}");
}

#[test]
fn short_text_is_close_to_the_middle_of_a_bubble_wider_at_the_top() {
    let region = region(&mask(WIDER_AT_THE_TOP.contains));
    let options = options(5.0, 30.0);
    let layout = fit(&region, "What?!", &font(), &options).unwrap();
    assert_close_to_middle(&WIDER_AT_THE_TOP, &layout);

    let at_top = aligned(VerticalAlign::Top, options);
    let largest = fit(&region, "What?!", &font(), &at_top).unwrap();
    assert!(layout.size < largest.size && layout.size > largest.size * 0.9);
}

#[test]
fn text_gets_smaller_to_be_close_to_a_narrow_middle() {
    for (shape, text) in [(HOURGLASS, "HELLO THERE"), (TRIANGLE, "WIDE")] {
        let region = region(&mask(shape.contains));
        let options = options(5.0, 100.0);
        let layout = fit(&region, text, &font(), &options).unwrap();
        assert_close_to_middle(&shape, &layout);

        let at_top = aligned(VerticalAlign::Top, options);
        let largest = fit(&region, text, &font(), &at_top).unwrap();
        assert!(layout.size < largest.size, "{}", shape.name);
    }
}

#[test]
fn center_gives_the_largest_size_that_fits_close_to_the_middle() {
    let mut smaller_than_anywhere = 0;
    for shape in SHAPES
        .iter()
        .chain([&WIDER_AT_THE_TOP, &HOURGLASS, &TRIANGLE])
    {
        let pixels = mask(shape.contains);
        let fit_at = |size| fit(&region(&pixels), SPEECH, &font(), &options(size, size));
        let best = fit(&region(&pixels), SPEECH, &font(), &options(5.0, 40.0)).unwrap();
        assert_close_to_middle(shape, &best);
        assert_eq!(fit_at(best.size).unwrap().lines, best.lines);

        let tried = std::iter::successors(Some(40.0), |size| Some(size * 0.98));
        let larger = tried.take_while(|&size| size > best.size + 0.001);
        for layout in larger.filter_map(|size| fit_at(size).ok()) {
            let distance = distance_from_middle(&pixels, &layout);
            assert!(distance > layout.size / 2.0 - PIXEL, "{}", shape.name);
            smaller_than_anywhere += 1;
        }
    }
    assert!(smaller_than_anywhere > 0);
    text_leaves_the_middle_only_as_far_as_it_needs_to();
}

#[test]
fn text_that_fits_only_far_from_the_middle_is_still_drawn() {
    let thin_neck = mask(|x, y| !(60.0..140.0).contains(&y) || (98.0..102.0).contains(&x));
    let region = region(&thin_neck);
    let options = options(10.0, 40.0);
    let layout = fit(&region, "HELLO", &font(), &options).unwrap();

    let at_top = aligned(VerticalAlign::Top, options);
    let largest = fit(&region, "HELLO", &font(), &at_top).unwrap();
    assert!((layout.size - largest.size).abs() < 0.001);
    let drawn = around(&letter_boxes(&layout, &[FONT]));
    assert!(
        close(drawn.bottom, 60.0) || close(drawn.top, 140.0),
        "{drawn:?}"
    );
}

#[test]
fn the_middle_and_the_bottom_are_exact_between_two_cells() {
    let (cell, rows) = (200.0 / 64.0, 61.0);
    let height = rows * cell;
    let drawn = |vertical| {
        let options = FitOptions {
            vertical,
            resolution: Resolution::new(64).unwrap(),
            ..options(20.0, 20.0)
        };
        let layout = fit(&rectangle(200.0, height), "HE", &font(), &options).unwrap();
        around(&letter_boxes(&layout, &[FONT]))
    };
    let center = drawn(VerticalAlign::Center);
    let middle = f32::midpoint(center.top, center.bottom);
    assert!((middle - height / 2.0).abs() < 0.01, "{center:?}");
    let bottom = drawn(VerticalAlign::Bottom).bottom;
    assert!((bottom - height).abs() < 0.01, "{bottom}");
}

/// Two lines fit exactly in the middle. One line fits only in the wide band, just beside it.
#[test]
fn one_line_wins_when_two_are_less_than_a_cell_closer_to_the_middle() {
    let options = FitOptions {
        resolution: Resolution::new(200).unwrap(),
        ..options(20.0, 20.0)
    };
    let line = |region: &Region| fit(region, "HE YOU", &font(), &options).unwrap();
    let letters = around(&letter_boxes(&line(&rectangle(200.0, 200.0)), &[FONT]));
    let band = (letters.bottom - letters.top).ceil();
    let band_top = (100.0 - band / 2.0).floor() + 3.0;
    let contains =
        |x: f32, y: f32| (band_top..band_top + band).contains(&y) || (70.0..130.0).contains(&x);
    let layout = line(&region(&mask(contains)));
    assert_eq!(texts(&layout), ["HE YOU"]);
}

/// The size and the first baseline that `Top` and `Bottom` gave before `Center` could change the size.
const AT_TOP_AND_BOTTOM: [(f32, f32, f32); 7] = [
    (19.723, 53.57, 56.06),
    (20.955, 48.87, 49.61),
    (16.78, 51.54, 68.99),
    (24.631, 26.95, 30.39),
    (28.373, 24.52, 37.14),
    (14.567, 140.04, 149.51),
    (16.115, 16.83, 16.83),
];

#[test]
fn top_and_bottom_keep_their_size_and_place() {
    for (shape, (size, top, bottom)) in SHAPES.iter().zip(AT_TOP_AND_BOTTOM) {
        for (vertical, baseline) in [(VerticalAlign::Top, top), (VerticalAlign::Bottom, bottom)] {
            let options = aligned(vertical, options(5.0, 40.0));
            let layout = fit(&region(&mask(shape.contains)), SPEECH, &font(), &options).unwrap();
            assert!((layout.size - size).abs() < 0.001, "{}", shape.name);
            let first = layout.lines[0].glyphs[0].y;
            assert!((first - baseline).abs() < 0.01, "{}: {first}", shape.name);
        }
    }
}

#[test]
fn no_larger_size_tried_fits() {
    one_word_is_as_large_as_its_shape();
    for (shape, percent) in SHAPES.iter().zip([2.0, 0.5, 10.0].into_iter().cycle()) {
        let region = region(&mask(shape.contains));
        let fit_between = |smallest, largest| {
            let options = FitOptions {
                tolerance: Tolerance::percent(percent).unwrap(),
                vertical: VerticalAlign::Top,
                ..options(smallest, largest)
            };
            fit(&region, SPEECH, &font(), &options).unwrap()
        };
        let best = fit_between(5.0, 40.0);
        assert_eq!(best.size_hit, SizeHit::Between);
        let ratio = 1.0 - percent / 100.0;
        let tried = std::iter::successors(Some(40.0), |size| Some(size * ratio));
        let larger: Vec<f32> = tried.take_while(|&size| size > best.size + 0.001).collect();
        let step_below = larger.last().unwrap() * ratio;
        assert!((best.size - step_below).abs() < 0.001, "{}", best.size);
        for size in larger {
            let found = fit_between(5.0, size);
            assert_ne!(found.size_hit, SizeHit::Max, "{}: {size} fits", shape.name);
        }
    }
    the_smallest_size_is_always_tried();
}

fn one_word_is_as_large_as_its_shape() {
    let precise = FitOptions {
        resolution: Resolution::new(1024).unwrap(),
        ..options(5.0, 300.0)
    };
    let layout = fit(&rectangle(150.0, 60.0), "WHAT", &font(), &precise).unwrap();
    let drawn = around(&letter_boxes(&layout, &[FONT]));
    let next = 1.0 / 0.98;
    let too_wide = (drawn.right - drawn.left) * next > 149.0;
    let too_tall = (drawn.bottom - drawn.top) * next > 59.0;
    assert!(too_wide || too_tall, "{} is not the largest", layout.size);
}

fn the_smallest_size_is_always_tried() {
    let region = rectangle(150.0, 60.0);
    let best = fit(&region, "WHAT", &font(), &options(5.0, 300.0)).unwrap();
    let next_step_is_below_the_smallest = FitOptions {
        tolerance: Tolerance::percent(50.0).unwrap(),
        ..options(best.size, best.size * 1.5)
    };
    let layout = fit(&region, "WHAT", &font(), &next_step_is_below_the_smallest).unwrap();
    assert_eq!(layout.size_hit, SizeHit::Min);
}

#[test]
fn every_word_is_there_in_order_and_split_words_continue() {
    let text = "That is completely unbelievable, and extraordinarily unfortunate.";
    let options = options(20.0, 20.0);
    let layout = fit(&rectangle(110.0, 400.0), text, &font(), &options).unwrap();

    let split = texts(&layout)
        .iter()
        .filter(|line| line.ends_with('-'))
        .count();
    assert!(split > 0, "{:?}", texts(&layout));
    let joined = texts(&layout).join(" ").replace("- ", "");
    assert_eq!(joined, text);
    assert!(
        layout
            .lines
            .is_sorted_by(|a, b| a.glyphs[0].y < b.glyphs[0].y)
    );
    without_hyphenation_no_word_is_split();
}

fn without_hyphenation_no_word_is_split() {
    let text = "completely unbelievable well-known";
    let whole = FitOptions {
        hyphenate: None,
        ..options(5.0, 40.0)
    };
    let region = rectangle(100.0, 300.0);
    let layout = fit(&region, text, &font(), &whole).unwrap();
    assert_eq!(texts(&layout), ["completely", "unbelievable", "well-known"]);

    let split = fit(&region, text, &font(), &options(5.0, 40.0)).unwrap();
    assert!(split.size > layout.size);
    assert!(texts(&split).iter().any(|line| line.ends_with('-')));
}

#[test]
fn text_goes_where_the_alignment_says() {
    let (width, height) = (300.0, 200.0);
    let drawn = |vertical, horizontal| {
        let options = FitOptions {
            vertical,
            horizontal,
            ..options(20.0, 20.0)
        };
        let layout = fit(&rectangle(width, height), "HI", &font(), &options).unwrap();
        around(&letter_boxes(&layout, &[FONT]))
    };

    let top_start = drawn(VerticalAlign::Top, HorizontalAlign::Start);
    assert!(close(top_start.top, 0.0) && close(top_start.left, 0.0));
    let center = drawn(VerticalAlign::Center, HorizontalAlign::Center);
    assert!(close(center.top, height - center.bottom));
    assert!(close(center.left, width - center.right));
    let bottom_end = drawn(VerticalAlign::Bottom, HorizontalAlign::End);
    assert!(close(bottom_end.bottom, height) && close(bottom_end.right, width));
    several_lines_are_aligned_as_one_block();
    text_goes_to_the_nearest_place_when_the_middle_is_too_narrow();
    small_text_follows_the_shape_instead_of_using_fewer_lines();
    text_leaves_the_middle_only_as_far_as_it_needs_to();
    every_part_of_a_row_counts_for_the_middle();
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 2.0
}

fn several_lines_are_aligned_as_one_block() {
    let height = 200.0;
    let drawn = |vertical, horizontal| {
        let options = FitOptions {
            vertical,
            horizontal,
            ..options(20.0, 20.0)
        };
        let layout = fit(&rectangle(60.0, height), "HI WHAT", &font(), &options).unwrap();
        assert_eq!(texts(&layout), ["HI", "WHAT"]);
        let letters = letter_boxes(&layout, &[FONT]);
        [around(&letters[..2]), around(&letters[2..])]
    };
    let [first, last] = drawn(VerticalAlign::Top, HorizontalAlign::Start);
    assert!(close(first.top, 0.0) && close(first.left, last.left));
    let [first, last] = drawn(VerticalAlign::Center, HorizontalAlign::Center);
    assert!(close(first.top, height - last.bottom));
    assert!(close(first.left + first.right, last.left + last.right));
    let [first, last] = drawn(VerticalAlign::Bottom, HorizontalAlign::End);
    assert!(close(last.bottom, height) && close(first.right, last.right));
}

fn text_goes_to_the_nearest_place_when_the_middle_is_too_narrow() {
    let neck = mask(|x, y| !(72.0..130.0).contains(&y) || x < 10.0);
    let layout = fit(&region(&neck), "HI", &font(), &options(20.0, 20.0)).unwrap();
    assert!(close(around(&letter_boxes(&layout, &[FONT])).bottom, 72.0));
}

fn small_text_follows_the_shape_instead_of_using_fewer_lines() {
    let pyramid = Region::from_polygon(&[(100.0, 0.0), (200.0, 200.0), (0.0, 200.0)]).unwrap();
    let drawn = |vertical| {
        let options = FitOptions {
            vertical,
            ..options(10.0, 10.0)
        };
        let text = "I told you not to open that door";
        let layout = fit(&pyramid, text, &font(), &options).unwrap();
        (layout.lines.len(), around(&letter_boxes(&layout, &[FONT])))
    };
    let (lines, top) = drawn(VerticalAlign::Top);
    assert!(lines > 3 && top.top < 30.0, "{lines} lines, {top:?}");
    let (_, center) = drawn(VerticalAlign::Center);
    let half_of_the_area_is_above = 200.0 / 2.0_f32.sqrt();
    let middle = f32::midpoint(center.top, center.bottom);
    assert!(close(middle, half_of_the_area_is_above), "{center:?}");
    let (lines, bottom) = drawn(VerticalAlign::Bottom);
    assert!(lines == 1 && close(bottom.bottom, 200.0), "{bottom:?}");
}

fn every_part_of_a_row_counts_for_the_middle() {
    let arch = mask(|x, y| y < 40.0 || !(80.0..120.0).contains(&x));
    let layout = fit(&region(&arch), "HI", &font(), &options(20.0, 20.0)).unwrap();
    let drawn = around(&letter_boxes(&layout, &[FONT]));
    let half_of_the_area_is_above = 95.0;
    let middle = f32::midpoint(drawn.top, drawn.bottom);
    assert!(close(middle, half_of_the_area_is_above), "{drawn:?}");
}

fn text_leaves_the_middle_only_as_far_as_it_needs_to() {
    let funnel = Region::from_polygon(&[(0.0, 0.0), (200.0, 0.0), (100.0, 200.0)]).unwrap();
    let layout = fit(&funnel, "WIDER", &font(), &options(48.0, 48.0)).unwrap();
    let drawn = around(&letter_boxes(&layout, &[FONT]));
    let width_at_the_bottom_of_the_text = 200.0 - drawn.bottom;
    let spare = width_at_the_bottom_of_the_text - (drawn.right - drawn.left);
    assert!((0.0..4.0).contains(&spare), "{drawn:?}");
}

fn scaled_options(scale: f32) -> FitOptions {
    FitOptions {
        line_gap: Distance::new(2.0 * scale).unwrap(),
        inset: Distance::new(3.0 * scale).unwrap(),
        outline: OutlineWidth::percent(8.0).unwrap(),
        ..options(5.0 * scale, 40.0 * scale)
    }
}

/// The same polygon and options, `scale` times as large and moved by `offset`.
fn fit_scaled(points: &[(f32, f32)], scale: f32, offset: (f32, f32)) -> Layout {
    let moved: Vec<(f32, f32)> = points
        .iter()
        .map(|(x, y)| (x * scale + offset.0, y * scale + offset.1))
        .collect();
    let region = Region::from_polygon(&moved).unwrap();
    fit(&region, SPEECH, &font(), &scaled_options(scale)).unwrap()
}

fn assert_same_layout(plain: &Layout, scaled: &Layout, scale: f32, offset: (f32, f32)) {
    let allowed = 0.01;
    assert_eq!(texts(plain), texts(scaled), "at scale {scale}");
    assert_eq!(plain.size_hit, scaled.size_hit);
    assert!((scaled.size / scale - plain.size).abs() < allowed);
    let glyphs = |layout: &Layout| -> Vec<_> {
        let lines = layout.lines.iter();
        lines.flat_map(|line| line.glyphs.clone()).collect()
    };
    for (a, b) in glyphs(plain).iter().zip(glyphs(scaled)) {
        let (x, y) = ((b.x - offset.0) / scale, (b.y - offset.1) / scale);
        let is_close = (a.x - x).abs() < allowed && (a.y - y).abs() < allowed;
        assert!(is_close, "at scale {scale}: {a:?} became {x},{y}");
    }
}

#[test]
fn another_scale_or_place_gives_the_same_layout() {
    for corners in [&SLANTED[..], &DENTED[..]] {
        let plain = fit_scaled(corners, 1.0, (0.0, 0.0));
        for scale in [0.0001, 0.005, 0.3, 1.7, 3.0, 1000.0, 1_000_000.0] {
            let scaled = fit_scaled(corners, scale, (0.0, 0.0));
            assert_same_layout(&plain, &scaled, scale, (0.0, 0.0));
        }
        let offset = (-300.0, 70.0);
        let moved = fit_scaled(corners, 1.0, offset);
        assert_same_layout(&plain, &moved, 1.0, offset);
    }
    enlarged_masks_give_the_same_layout();
}

fn enlarged_masks_give_the_same_layout() {
    let side = usize::from(SIDE);
    for shape in &SHAPES {
        let pixels = mask(shape.contains);
        let plain = fit(&region(&pixels), SPEECH, &font(), &scaled_options(1.0)).unwrap();
        for times in [2_u8, 3, 5] {
            let factor = usize::from(times);
            let enlarged: Vec<u8> = (0..side * factor)
                .flat_map(|y| (0..side * factor).map(move |x| (x / factor, y / factor)))
                .map(|(x, y)| pixels[y * side + x])
                .collect();
            let region = Region::from_mask(side * factor, side * factor, &enlarged).unwrap();
            let scale = f32::from(times);
            let scaled = fit(&region, SPEECH, &font(), &scaled_options(scale)).unwrap();
            assert_same_layout(&plain, &scaled, scale, (0.0, 0.0));
        }
    }
}

#[test]
fn every_outcome_is_reported() {
    let region = rectangle(100.0, 60.0);
    let hit = |smallest, largest| {
        fit(&region, "WHAT", &font(), &options(smallest, largest)).map(|layout| layout.size_hit)
    };
    assert_eq!(hit(5.0, 10.0), Ok(SizeHit::Max));
    assert_eq!(hit(10.0, 10.0), Ok(SizeHit::Max));
    assert_eq!(hit(5.0, 200.0), Ok(SizeHit::Between));
    the_smallest_size_is_always_tried();
    assert_eq!(hit(50.0, 60.0), Err(FitError::TooLongAtMinSize));
    text_that_cannot_fit_has_a_reason();
    bad_shapes_have_a_reason();
    bad_fonts_and_options_have_a_reason();
}

fn text_that_cannot_fit_has_a_reason() {
    let region = rectangle(60.0, 30.0);
    let problem = |text| fit(&region, text, &font(), &options(10.0, 20.0)).err();
    assert_eq!(problem(SPEECH), Some(FitError::TooLongAtMinSize));
    assert_eq!(problem(" \n "), Some(FitError::EmptyText));
    let missing = FitError::MissingGlyphs(vec!['字', '漢']);
    assert_eq!(problem("a漢b字"), Some(missing));
    let sliver = fit(&rectangle(60.0, 4.0), "Hi", &font(), &options(10.0, 20.0));
    assert_eq!(sliver.err(), Some(FitError::RegionTooSmall));
}

fn bad_shapes_have_a_reason() {
    let wrong_count = RegionError::WrongPixelCount {
        expected: 4,
        actual: 3,
    };
    let empty = Some(RegionError::Empty);
    let mask_problem = |pixels: &[u8]| Region::from_mask(2, 2, pixels).err();
    assert_eq!(mask_problem(&[1; 3]), Some(wrong_count));
    assert_eq!(mask_problem(&[0; 4]), empty);
    assert_eq!(Region::from_mask(0, 5, &[]).err(), empty);

    let problem = |points: &[(f32, f32)]| Region::from_polygon(points).err();
    let (start, flat) = ((0.0, 0.0), (9.0, 0.0));
    assert_eq!(problem(&[start, flat]), Some(RegionError::TooFewPoints));
    let nothing_inside: [&[(f32, f32)]; 4] = [
        &[start, flat, flat],
        &[start, (5.0, 5.0), (9.0, 9.0)],
        &[start, (0.1, 0.3), (0.7, 2.1)],
        &[start, (5.0, 5.0), (9.0, 0.0), (5.0, 5.0)],
    ];
    assert!(nothing_inside.iter().all(|points| problem(points) == empty));
    let figure_eights: [&[(f32, f32)]; 2] = [
        &[start, (90.0, 90.0), (90.0, 0.0), (0.0, 90.0)],
        &[start, (60.0, 100.0), (0.0, 100.0), (40.0, 0.0)],
    ];
    assert!(figure_eights.iter().all(|points| problem(points).is_none()));
    let long_flat_spike = [start, flat, (5.0, 5.0), start, (-20.0, 100.0)];
    assert_eq!(problem(&long_flat_spike), None);
    for far in [f32::NAN, f32::INFINITY, 1.1e9, -1.1e9] {
        let points = [start, (far, 0.0), (0.0, 9.0)];
        assert_eq!(problem(&points), Some(RegionError::PointOutOfRange));
    }
}

fn bad_fonts_and_options_have_a_reason() {
    let unreadable = Some(FontError::Unreadable);
    assert_eq!(Font::from_bytes(*b"not a font", 0).err(), unreadable);
    assert_eq!(Font::from_bytes(FONT, 1).err(), unreadable);
    assert_eq!(Font::from_bytes(&FONT[..200], 0).err(), unreadable);

    for (smallest, largest) in [(20.0, 10.0), (0.0, 10.0), (5.0, 1.1e9), (5.0, f32::NAN)] {
        assert!(SizeRange::new(smallest, largest).is_err());
    }
    for percent in [-1.0, 101.0, f32::NAN] {
        assert!(Tolerance::percent(percent).is_err());
        assert!(OutlineWidth::percent(percent).is_err());
    }
    assert!(Tolerance::percent(0.05).is_err());
    assert!(Resolution::new(63).is_err());
    assert!(Resolution::new(4097).is_err());
    assert!(Distance::new(-1.0).is_err());
    assert!(Distance::new(f32::INFINITY).is_err());
}

#[test]
fn a_shape_lower_or_narrower_than_the_font_size_can_hold_text() {
    for (shape, text) in [((200.0, 40.0), "no"), ((30.0, 200.0), "I")] {
        let region = rectangle(shape.0, shape.1);
        let layout = fit(&region, text, &font(), &options(45.0, 60.0));
        assert!(layout.is_ok(), "{text}: {layout:?}");
    }
}

#[test]
fn empty_rows_between_parts_are_no_room_for_a_line() {
    let pixels: Vec<u8> = (0..100 * 100)
        .map(|pixel| u8::from(!(12 * 100..88 * 100).contains(&pixel)))
        .collect();
    let bars = Region::from_mask(100, 100, &pixels).unwrap();
    let wide_outline = FitOptions {
        outline: OutlineWidth::percent(50.0).unwrap(),
        ..options(10.0, 10.0)
    };
    let result = fit(&bars, "HI", &font(), &wide_outline);
    assert_eq!(result.err(), Some(FitError::RegionTooSmall));
}

#[test]
fn text_far_smaller_than_a_cell_still_fits() {
    let region = rectangle(1_000_000.0, 1_000_000.0);
    let tiny = FitOptions {
        line_gap: Distance::new(0.0).unwrap(),
        ..options(3.0, 3.0)
    };
    let layout = fit(&region, "HI YOU", &font(), &tiny).unwrap();
    assert_eq!(texts(&layout), ["HI YOU"]);
}

#[test]
fn extreme_but_valid_options_do_not_break_the_search() {
    let far = Distance::new(f32::MAX).unwrap();
    let huge = FitOptions {
        sizes: SizeRange::new(0.000_001, 1_000_000_000.0).unwrap(),
        tolerance: Tolerance::percent(0.1).unwrap(),
        line_gap: far,
        ..options(5.0, 30.0)
    };
    let layout = fit(&rectangle(150.0, 60.0), "WHAT NOW", &font(), &huge).unwrap();
    assert_eq!(texts(&layout), ["WHAT NOW"]);

    let no_room = FitOptions { inset: far, ..huge };
    let result = fit(&rectangle(150.0, 60.0), "WHAT", &font(), &no_room);
    assert_eq!(result.err(), Some(FitError::RegionTooSmall));
}
