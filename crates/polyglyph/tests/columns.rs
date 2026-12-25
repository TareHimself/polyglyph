//! Text that runs from top to bottom and from right to left.
#![cfg(feature = "render")]

mod common;
mod letters;
mod stripped;

use std::f32::consts::TAU;

use common::{FONT, font, options, pack};
use harfrust::{Buffer, Direction as Shaping, ShapeOptions, ShaperFont};
use letters::{Rect, around, letter_boxes, texts};
use polyglyph::{
    Canvas, Colors, ColumnAlign, Direction, DrawError, FitError, FitOptions, FontPack, Glyph,
    HorizontalAlign, Layout, Line, OutlineWidth, Pixels, Region, TextArea, VerticalAlign, draw,
    fit,
};
use stripped::without_vertical_forms;

const JAPANESE: &[u8] = include_bytes!("fonts/NotoSansJP-Cut.ttf");
const KOREAN: &[u8] = include_bytes!("fonts/NotoSansKR-Cut.ttf");
/// It has no vertical measurements.
const VIETNAMESE: &[u8] = include_bytes!("fonts/NotoSans-Cut.ttf");
const SAME_HEIGHT: Direction = Direction::Columns(ColumnAlign::SameHeight);
const SEPARATE: Direction = Direction::Columns(ColumnAlign::Separate);
const SPEECH: &str = "「えっ、ちょっと待って…！」と彼は言った。";
const SIZE: f32 = 20.0;
const SIDE: u16 = 200;

type Corners = Vec<(f32, f32)>;

fn rectangle(width: f32, height: f32) -> Corners {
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

fn oval() -> Corners {
    star(48, |_| 1.0)
}

fn columns(smallest: f32, largest: f32, direction: Direction) -> FitOptions {
    FitOptions {
        direction,
        ..options(smallest, largest)
    }
}

fn fitted(corners: &Corners, text: &str, fonts: &FontPack, options: &FitOptions) -> Layout {
    let region = Region::from_polygon(corners).unwrap();
    fit(&region, text, fonts, options).unwrap()
}

/// The glyphs of `text` in one column at a fixed size.
fn column(text: &str, fonts: &[&[u8]]) -> Vec<Glyph> {
    let options = columns(SIZE, SIZE, SAME_HEIGHT);
    let layout = fitted(&rectangle(40.0, 900.0), text, &pack(fonts), &options);
    assert_eq!(layout.lines.len(), 1, "{text}");
    layout.lines[0].glyphs.clone()
}

/// The drawn box of every glyph of `text` in one column.
fn boxes(text: &str, fonts: &[&'static [u8]]) -> Vec<Rect> {
    let glyphs = column(text, fonts);
    let line = Line {
        text: text.into(),
        glyphs,
    };
    let layout = Layout {
        size: SIZE,
        size_hit: polyglyph::SizeHit::Max,
        lines: vec![line],
    };
    letter_boxes(&layout, fonts)
}

fn boxes_of_columns(layout: &Layout) -> Vec<Rect> {
    let lines = layout.lines.iter().map(|line| Layout {
        lines: vec![line.clone()],
        ..layout.clone()
    });
    lines
        .map(|column| around(&letter_boxes(&column, &[JAPANESE])))
        .collect()
}

fn glyph_id(font: &'static [u8], letter: char) -> u32 {
    let face = harfrust::Font::new(font, 0).unwrap();
    face.charmap().map_unicode(letter).unwrap().to_u32()
}

fn vertical_form(letter: char) -> u32 {
    let face = harfrust::Font::new(JAPANESE, 0).unwrap();
    let mut buffer = Buffer::new();
    buffer.push_str(&letter.to_string());
    buffer.set_direction(Shaping::TopToBottom);
    buffer.guess_segment_properties();
    harfrust::shape(&ShaperFont::new(&face), &mut buffer, ShapeOptions::new()).unwrap();
    buffer.glyph_infos()[0].glyph_id
}

#[test]
fn text_runs_from_top_to_bottom_and_from_right_to_left() {
    let fonts = pack(&[JAPANESE]);
    for direction in [SAME_HEIGHT, SEPARATE] {
        let options = columns(5.0, 60.0, direction);
        let layout = fitted(&rectangle(110.0, 180.0), SPEECH, &fonts, &options);
        assert!(layout.lines.len() > 1);
        assert_eq!(texts(&layout).concat(), SPEECH);
        for column in &layout.lines {
            assert!(column.glyphs.iter().map(|glyph| glyph.y).is_sorted());
        }
        for pair in boxes_of_columns(&layout).windows(2) {
            assert!(pair[1].right <= pair[0].left);
        }
    }
}

#[test]
fn columns_start_at_the_same_height_or_are_each_placed_on_their_own() {
    let fonts = pack(&[JAPANESE]);
    let text = "彼は今日は天気がいいと言った";
    let in_oval = |direction| fitted(&oval(), text, &fonts, &columns(5.0, 60.0, direction));
    let first_cells = |layout: &Layout| -> Vec<f32> {
        let starts = layout.lines.iter().map(|line| line.glyphs[0].y);
        starts.map(|y| y / layout.size).collect()
    };
    let farthest_apart = |values: &[f32]| {
        let top = values.iter().copied().fold(f32::MAX, f32::min);
        let bottom = values.iter().copied().fold(f32::MIN, f32::max);
        bottom - top
    };

    let same = in_oval(SAME_HEIGHT);
    assert!(same.lines.len() > 2);
    assert!(farthest_apart(&first_cells(&same)) < 0.001);
    let by_default = in_oval(Direction::Columns(ColumnAlign::default()));
    assert_eq!(by_default, same);

    let separate = in_oval(SEPARATE);
    assert!(separate.size > same.size);
    assert!(farthest_apart(&first_cells(&separate)) > 0.5);
    for column in boxes_of_columns(&separate) {
        let middle = f32::midpoint(column.top, column.bottom);
        assert!((middle - f32::from(SIDE) / 2.0).abs() < 0.1 * separate.size);
    }
}

#[test]
fn a_flat_letter_does_not_move_up_at_the_start_of_a_column() {
    let fonts = pack(&[JAPANESE]);
    let options = columns(30.0, 30.0, SAME_HEIGHT);
    let layout = fitted(&rectangle(80.0, 70.0), "一人天気", &fonts, &options);
    assert_eq!(texts(&layout), ["一人", "天気"]);
    let [flat, tall] = [0, 1].map(|line| layout.lines[line].glyphs[0].y);
    assert!((flat - tall).abs() < 0.001);
}

const VERTICAL: [VerticalAlign; 3] = [
    VerticalAlign::Top,
    VerticalAlign::Center,
    VerticalAlign::Bottom,
];
const HORIZONTAL: [HorizontalAlign; 3] = [
    HorizontalAlign::Start,
    HorizontalAlign::Center,
    HorizontalAlign::End,
];

#[test]
fn alignments_move_the_columns_and_nothing_is_drawn_outside() {
    let fonts = pack(&[JAPANESE]);
    for direction in [SAME_HEIGHT, SEPARATE] {
        for (across, horizontal) in HORIZONTAL.into_iter().enumerate() {
            for (down, vertical) in VERTICAL.into_iter().enumerate() {
                let aligned = |smallest, largest, outline| FitOptions {
                    vertical,
                    horizontal,
                    outline: OutlineWidth::percent(outline).unwrap(),
                    ..columns(smallest, largest, direction)
                };
                let box_ = fitted(
                    &rectangle(200.0, 200.0),
                    "天気気天",
                    &fonts,
                    &aligned(30.0, 30.0, 0.0),
                );
                assert_near_side(&box_, [across, down]);
                for (index, corners) in shapes().iter().enumerate() {
                    let outline = [0.0, 9.0][(index + across + down) % 2];
                    let options = aligned(5.0, 50.0, outline);
                    assert_draws_only_inside(corners, SPEECH, &fonts, options);
                }
            }
        }
    }
}

fn assert_near_side(layout: &Layout, [across, down]: [usize; 2]) {
    let drawn = around(&letter_boxes(layout, &[JAPANESE]));
    let far = f32::from(SIDE);
    let from_right = [0.0, (far - 30.0) / 2.0, far - 30.0][across];
    let from_top = [0.0, (far - 120.0) / 2.0, far - 120.0][down];
    assert!((far - drawn.right - from_right).abs() < 6.0, "{drawn:?}");
    assert!((drawn.top - from_top).abs() < 6.0, "{drawn:?}");
}

fn shapes() -> [Corners; 4] {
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

fn assert_draws_only_inside(corners: &Corners, text: &str, fonts: &FontPack, options: FitOptions) {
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

#[test]
fn english_is_turned_and_japanese_and_chinese_letters_stand() {
    let glyphs = column("彼のWELL「スー」、。っ气你2026", &[JAPANESE]);
    let turned: Vec<bool> = glyphs.iter().map(|glyph| glyph.turned).collect();
    let expected = [vec![false; 2], vec![true; 4], vec![false; 9], vec![true; 4]].concat();
    assert_eq!(turned, expected);

    let upright = "彼の「スー」、。っ气你".chars();
    let ids = glyphs.iter().filter(|glyph| !glyph.turned);
    for (letter, glyph) in upright.zip(ids) {
        assert_eq!(glyph.id, vertical_form(letter), "{letter}");
    }
    for letter in "「」ー、。っ".chars() {
        assert_ne!(
            vertical_form(letter),
            glyph_id(JAPANESE, letter),
            "{letter}"
        );
    }

    let [w, e] = [2, 3].map(|at| glyphs[at]);
    assert!((w.x - e.x).abs() < 0.001 && e.y > w.y);

    let english = column("Meet me at 12, OK!?", &[FONT]);
    assert!(english.iter().all(|glyph| glyph.turned));
    let korean = column("안녕♥", &[KOREAN]);
    assert!(korean.iter().all(|glyph| !glyph.turned));
}

#[test]
fn a_turned_word_looks_like_the_word_in_a_row() {
    let row = fitted(
        &rectangle(200.0, 40.0),
        "WELL",
        &font(),
        &options(SIZE, SIZE),
    );
    let turned = column("WELL", &[FONT]);
    for (pair, across) in turned.windows(2).zip(row.lines[0].glyphs.windows(2)) {
        assert!((pair[1].y - pair[0].y - (across[1].x - across[0].x)).abs() < 0.001);
    }
    let drawn = around(&boxes("WELL", &[FONT]));
    assert!(drawn.bottom - drawn.top > 2.0 * (drawn.right - drawn.left));
}

#[test]
fn short_numbers_and_marks_stand_and_two_share_a_cell() {
    let plain = column("第話", &[JAPANESE]);
    for (text, drawn) in [("第12話", "12"), ("第!?話", "!?"), ("第！？話", "!?")] {
        let glyphs = column(text, &[JAPANESE]);
        let ids: Vec<u32> = drawn.chars().map(|c| glyph_id(JAPANESE, c)).collect();
        assert_eq!([glyphs[1].id, glyphs[2].id][..], ids, "{text}");
        assert!(glyphs.iter().all(|glyph| !glyph.turned));
        assert!((glyphs[1].y - glyphs[2].y).abs() < 0.001 && glyphs[1].x < glyphs[2].x);
        let cells = (glyphs[3].y - glyphs[0].y) / (plain[1].y - plain[0].y);
        assert!((cells - 2.0).abs() < 0.01, "{text} {cells}");

        let boxes = boxes(text, &[JAPANESE]);
        let (cell, pair) = (around(&[boxes[0], boxes[3]]), around(&boxes[1..3]));
        let middle = |rect: Rect| f32::midpoint(rect.left, rect.right);
        assert!((middle(cell) - middle(pair)).abs() < 0.1 * SIZE, "{text}");
        assert!(boxes[0].bottom < pair.top && pair.bottom < boxes[3].top);
    }

    for text in ["5人", "人A", "話？", "話!!!"] {
        let glyphs = column(text, &[JAPANESE]);
        assert!(glyphs.iter().all(|glyph| !glyph.turned), "{text}");
        assert!(
            glyphs.windows(2).all(|pair| pair[0].y < pair[1].y),
            "{text}"
        );
    }
    for text in ["話100", "3.5%の", "OK!?の"] {
        let glyphs = column(text, &[JAPANESE]);
        assert!(glyphs.iter().any(|glyph| glyph.turned), "{text}");
    }

    let layout = fitted(
        &rectangle(40.0, 900.0),
        "第12話！？",
        &pack(&[JAPANESE]),
        &columns(SIZE, SIZE, SAME_HEIGHT),
    );
    assert_eq!(texts(&layout), ["第12話！？"]);
}

fn postures(line: &Line) -> impl Iterator<Item = (char, bool)> {
    let letters = line.text.chars().zip(&line.glyphs);
    letters
        .map(|(letter, glyph)| (letter, glyph.turned))
        .filter(|(letter, _)| *letter != '-')
}

#[test]
fn a_split_word_keeps_the_posture_of_its_letters_and_stays_inside() {
    let files = [JAPANESE, KOREAN, FONT];
    let fonts = pack(&files);
    let options = columns(SIZE, SIZE, SAME_HEIGHT);
    let words = [
        "スCOVID-19",
        "の第3-4話",
        "天T-W天",
        "안녕COVID-19안",
        "人UNBELIEVABLE12-34",
        "A-B-C気",
    ];
    for word in words {
        let whole = fitted(&rectangle(40.0, 900.0), word, &fonts, &options);
        let expected: Vec<_> = postures(&whole.lines[0]).collect();
        let mut splits = 0;
        for (columns, height) in
            (1..8_u8).flat_map(|n| (20..160_u8).step_by(9).map(move |h| (n, h)))
        {
            let (width, height) = (22.0 * f32::from(columns) - 1.0, f32::from(height));
            let region = Region::from_polygon(&rectangle(width, height)).unwrap();
            let Ok(layout) = fit(&region, word, &fonts, &options) else {
                continue;
            };
            splits += usize::from(layout.lines.len() > 1);
            let actual: Vec<_> = layout.lines.iter().flat_map(postures).collect();
            assert_eq!(actual, expected, "{:?}", texts(&layout));
            let drawn = around(&letter_boxes(&layout, &files));
            let is_inside = drawn.left > -0.01
                && drawn.right < width + 0.01
                && drawn.top > -0.01
                && drawn.bottom < height + 0.01;
            assert!(
                is_inside,
                "{:?} {drawn:?} in {width}x{height}",
                texts(&layout)
            );
        }
        assert!(splits > 3, "{word}");
    }
}

#[test]
fn two_marks_from_different_fonts_share_a_cell() {
    let fonts = [FONT, JAPANESE];
    for text in ["彼！?", "彼!？", "彼！？", "彼!?"] {
        let glyphs = column(text, &fonts);
        assert!((glyphs[1].y - glyphs[2].y).abs() < 0.001, "{text}");
        assert!(glyphs[1].font == glyphs[2].font && glyphs[1].x < glyphs[2].x);
    }
}

#[test]
fn a_font_without_vertical_forms_gives_readable_columns() {
    let bytes = without_vertical_forms(JAPANESE);
    let without: &'static [u8] = bytes.leak();
    let text = "「スー」、。っ話";
    let expected = boxes(text, &[JAPANESE]);
    for fonts in [vec![without], vec![FONT, without], vec![without, JAPANESE]] {
        let glyphs = column(text, &fonts);
        let main = usize::from(fonts[0] == FONT);
        assert!(glyphs.iter().all(|glyph| glyph.font == main));
        let turned: Vec<bool> = glyphs.iter().map(|glyph| glyph.turned).collect();
        let lies = [true, false, true, true, false, false, false, false];
        assert_eq!(turned, lies);

        let actual = boxes(text, &fonts);
        for ((letter, actual), expected) in text.chars().zip(actual).zip(&expected) {
            let middle = |rect: Rect| {
                let across = f32::midpoint(rect.left, rect.right);
                (across, f32::midpoint(rect.top, rect.bottom))
            };
            let (a, b) = (middle(actual), middle(*expected));
            assert!(
                (a.0 - b.0).abs() < 0.2 * SIZE && (a.1 - b.1).abs() < 0.2 * SIZE,
                "{letter}: {a:?} {b:?}"
            );
        }
    }
}

#[test]
fn a_font_without_vertical_forms_stays_inside_the_shape() {
    let bytes = without_vertical_forms(JAPANESE);
    let fonts = pack(&[FONT, &bytes]);
    for corners in shapes() {
        for direction in [SAME_HEIGHT, SEPARATE] {
            let options = columns(5.0, 50.0, direction);
            assert_draws_only_inside(&corners, SPEECH, &fonts, options);
        }
    }
}

#[test]
fn an_accent_keeps_its_place_on_an_upright_letter() {
    let letter = "x\u{323}";
    let row = fitted(
        &rectangle(200.0, 40.0),
        letter,
        &pack(&[VIETNAMESE]),
        &options(SIZE, SIZE),
    );
    let accent_from_base = |glyphs: &[Glyph]| {
        assert!(!glyphs[0].turned);
        (glyphs[1].x - glyphs[0].x, glyphs[1].y - glyphs[0].y)
    };
    let in_row = accent_from_base(&row.lines[0].glyphs);
    let beside_japanese = column(&format!("{letter}天"), &[VIETNAMESE, JAPANESE]);
    let in_column = accent_from_base(&beside_japanese[..2]);
    assert!(
        (in_row.0 - in_column.0).abs() < 0.05,
        "{in_row:?} {in_column:?}"
    );
    assert!(
        (in_row.1 - in_column.1).abs() < 0.05,
        "{in_row:?} {in_column:?}"
    );
}

#[test]
fn a_text_that_cannot_be_set_in_columns_says_why() {
    let options = columns(20.0, 30.0, SAME_HEIGHT);
    let error = |corners: Corners, text| {
        let region = Region::from_polygon(&corners).unwrap();
        fit(&region, text, &pack(&[JAPANESE]), &options).unwrap_err()
    };
    let small = || rectangle(50.0, 50.0);
    assert_eq!(error(small(), " "), FitError::EmptyText);
    assert_eq!(error(small(), SPEECH), FitError::TooLongAtMinSize);
    assert_eq!(error(rectangle(10.0, 90.0), "天"), FitError::RegionTooSmall);
    let missing = FitError::MissingGlyphs(vec!['안']);
    assert_eq!(error(small(), "天안!?"), missing);
    let full_width = fit(
        &Region::from_polygon(&small()).unwrap(),
        "！？",
        &font(),
        &options,
    );
    assert_eq!(full_width, Err(FitError::MissingGlyphs(vec!['！', '？'])));
}
