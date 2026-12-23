#![cfg(feature = "render")]

mod common;
mod letters;
mod tables;

use common::{FONT, font, options};
use letters::{Rect, around, letter_boxes, texts};
use polyglyph::{
    Canvas, Colors, DrawError, FitError, FitOptions, Font, FontPack, Glyph, Layout, Pixels, Region,
    TextArea, draw, fit,
};
use tables::{curves_of, glyph_id};

const KOREAN: &[u8] = include_bytes!("fonts/NotoSansKR-Cut.ttf");
/// It has 2048 units per em, and the other fonts have 1000.
const VIETNAMESE: &[u8] = include_bytes!("fonts/NotoSans-Cut.ttf");
const PACK: [&[u8]; 3] = [FONT, KOREAN, VIETNAMESE];
const KOREAN_LINE_HEIGHT: f32 = 1.448;

const WIDTH: u16 = 300;
const HEIGHT: u16 = 160;
const COLORS: Colors = Colors {
    text: [200, 30, 20],
    outline: [250, 220, 40],
};

fn pack(fonts: &[&[u8]]) -> FontPack {
    let mut fonts = fonts
        .iter()
        .map(|&bytes| Font::from_bytes(bytes, 0).unwrap());
    FontPack::new(fonts.next().unwrap(), fonts)
}

fn rectangle(width: f32, height: f32) -> Region {
    Region::from_polygon(&[(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)]).unwrap()
}

fn glyphs(layout: &Layout) -> impl Iterator<Item = &Glyph> {
    layout.lines.iter().flat_map(|line| &line.glyphs)
}

fn fonts_of(text: &str, fonts: &FontPack) -> Vec<usize> {
    let layout = fit(&rectangle(900.0, 60.0), text, fonts, &options(20.0, 20.0)).unwrap();
    glyphs(&layout).map(|glyph| glyph.font).collect()
}

type Drawn = (Vec<Result<Layout, DrawError>>, Vec<u8>, Vec<u8>);

fn drawn(texts: &[(&str, &FontPack)], options: FitOptions) -> Drawn {
    let region = rectangle(WIDTH.into(), HEIGHT.into());
    let areas: Vec<TextArea> = texts
        .iter()
        .map(|&(text, font)| TextArea {
            region: &region,
            text,
            font,
            options,
            colors: COLORS,
        })
        .collect();
    let size = usize::from(WIDTH) * usize::from(HEIGHT);
    let (mut text, mut mask) = (vec![0; size * 3], vec![0; size]);
    let (width, height) = (WIDTH.into(), HEIGHT.into());
    let mut canvas = Canvas::new(width, height, Pixels::Rgb, &mut text, &mut mask, None).unwrap();
    let results = draw(&mut canvas, &areas);
    (results, text, mask)
}

#[test]
fn a_word_that_needs_a_fallback_stays_in_the_first_font_with_all_its_letters() {
    let fonts = pack(&PACK);
    assert_eq!(fonts_of("được", &fonts), [2; 4]);
    assert_eq!(fonts_of("Hi được", &fonts), [0, 0, 2, 2, 2, 2]);
    assert_eq!(fonts_of("hi안", &fonts), [1; 3]);
    assert_eq!(fonts_of("ox\u{323}", &fonts)[0], 2);

    let word = "UNBELIEV\u{1ea0}BLE";
    let layout = fit(&rectangle(110.0, 200.0), word, &fonts, &options(20.0, 20.0)).unwrap();
    let lines = texts(&layout);
    assert!(lines.len() > 1 && lines[0].ends_with('-'));
    assert_eq!(lines.concat().replace('-', ""), word);
    assert!(lines[0].is_ascii());
    assert!(glyphs(&layout).all(|glyph| glyph.font == 2));
}

#[test]
fn a_word_that_no_font_has_takes_each_letter_from_the_first_font_with_it() {
    let fonts = pack(&PACK);
    assert_eq!(fonts_of("aợ안b", &fonts), [0, 2, 1, 0]);
    let accented = fonts_of("안x\u{323}", &fonts);
    assert_eq!(accented[0], 1);
    assert!(accented[1..].iter().all(|&font| font == 2));
}

#[test]
fn a_hyphen_comes_from_another_font_when_the_font_of_the_word_has_none() {
    let word = "UNBELIEV안BLE";
    let region = rectangle(110.0, 200.0);
    let layout = fit(&region, word, &pack(&PACK), &options(20.0, 20.0)).unwrap();
    let (last, whole) = layout.lines.split_last().unwrap();
    assert_ne!(whole, []);
    for line in whole {
        let (hyphen, letters) = line.glyphs.split_last().unwrap();
        assert_eq!((hyphen.font, hyphen.id), (0, glyph_id(FONT, '-')));
        assert!(letters.iter().all(|glyph| glyph.font == 1));
    }
    assert!(last.glyphs.iter().all(|glyph| glyph.font == 1));
}

#[test]
fn an_invisible_character_does_not_change_the_font() {
    let fonts = pack(&PACK);
    for invisible in ['\u{ad}', '\u{200b}', '\u{2060}', '\u{feff}'] {
        for (word, font) in [
            ("UNBELIEV_\u{1ea0}BLE", 2),
            ("안_녕", 1),
            ("_안", 1),
            ("♥_", 1),
        ] {
            let word = word.replace('_', &invisible.to_string());
            let used = fonts_of(&word, &fonts);
            assert!(used.iter().all(|&used| used == font), "{word:?} {used:?}");
        }
        let mixed = fonts_of(&format!("안{invisible}ợ"), &fonts);
        assert!(!mixed.contains(&0), "{mixed:?}");
    }
}

#[test]
fn a_symbol_changes_font_without_the_word_beside_it() {
    let fonts = pack(&PACK);
    assert_eq!(fonts_of("you♥", &fonts), [0, 0, 0, 1]);
    assert_eq!(fonts_of("♥you♥me!", &fonts), [1, 0, 0, 0, 1, 0, 0, 0]);
    assert_eq!(fonts_of("ừ♥!", &fonts), [2, 1, 0]);

    let with_emoji_style = fonts_of("you♥\u{fe0f}", &fonts);
    assert_eq!(with_emoji_style[..4], [0, 0, 0, 1]);
}

fn with_blank(font: &'static [u8], letter: char) -> Vec<u8> {
    let mut bytes = font.to_vec();
    let start = curves_of(font, letter);
    bytes[start..start + 10].fill(0);
    bytes
}

#[test]
fn a_letter_with_unusable_curves_comes_from_a_fallback() {
    let mut bytes = FONT.to_vec();
    let first_contour_end = curves_of(FONT, 'Q') + 10;
    bytes[first_contour_end..first_contour_end + 2].fill(0xFF);
    assert_eq!(fonts_of("QUIET", &pack(&[&bytes, FONT])), [1; 5]);
}

#[test]
fn a_letter_that_is_blank_in_the_main_font_comes_from_a_fallback() {
    let bytes = with_blank(KOREAN, '♥');
    let with_fallback = pack(&[&bytes, KOREAN]);
    assert_eq!(fonts_of("사랑♥", &with_fallback), [0, 0, 1]);

    let options = options(30.0, 30.0);
    let (results, _, mask) = drawn(&[("♥", &with_fallback)], options);
    assert!(results[0].is_ok());
    assert!(mask.contains(&255));

    let accent_needs_fallback = pack(&[&with_blank(VIETNAMESE, 'ê'), VIETNAMESE]);
    assert_eq!(fonts_of("ê", &accent_needs_fallback), [1]);
    assert_eq!(fonts_of("e\u{302}", &accent_needs_fallback), [1]);

    let blank_everywhere = pack(&[&bytes, FONT, &bytes]);
    let result = fit(
        &rectangle(200.0, 60.0),
        "사랑♥",
        &blank_everywhere,
        &options,
    );
    assert!(glyphs(&result.unwrap()).all(|glyph| glyph.font == 0));
}

#[test]
fn a_letter_that_no_font_has_is_named_and_other_texts_are_drawn() {
    let fonts = pack(&PACK);
    let options = options(10.0, 30.0);
    let (results, text, mask) = drawn(
        &[
            ("I ♥ 안녕", &fonts),
            ("được 漢♥字漢", &fonts),
            ("ừ", &fonts),
        ],
        options,
    );
    let unknown_accent = fit(&rectangle(200.0, 60.0), "안\u{323}", &fonts, &options);
    let accent = FitError::MissingGlyphs(vec!['\u{323}']);
    assert_eq!(unknown_accent, Err(accent));
    let missing = FitError::MissingGlyphs(vec!['字', '漢']);
    assert_eq!(results[1], Err(DrawError::Fit(missing)));

    let (expected, good_text, good_mask) = drawn(&[("I ♥ 안녕", &fonts), ("ừ", &fonts)], options);
    assert!(expected.iter().all(Result::is_ok));
    assert_eq!([&results[0], &results[2]], [&expected[0], &expected[1]]);
    assert!(text == good_text && mask == good_mask);
}

#[test]
fn every_glyph_says_which_font_it_came_from() {
    let fonts = pack(&PACK);
    let words = ["Hello", "được", "Привет", "안녕", "♥"];
    let (results, _, mask) = drawn(&[(&words.join(" "), &fonts)], options(10.0, 40.0));
    let layout = results[0].as_ref().unwrap();

    let expected: Vec<(usize, u32)> = words
        .iter()
        .zip([0, 2, 2, 1, 1])
        .flat_map(|(word, font)| word.chars().map(move |letter| (font, letter)))
        .map(|(font, letter)| (font, glyph_id(PACK[font], letter)))
        .collect();
    let actual: Vec<_> = glyphs(layout).map(|glyph| (glyph.font, glyph.id)).collect();
    assert_eq!(actual, expected);

    let letters = letter_boxes(layout, &PACK);
    assert_drawn_exactly_in(&letters, &mask);
    let all = around(&letters);
    assert!(all.left >= 0.0 && all.right <= f32::from(WIDTH));
    assert!(all.top >= 0.0 && all.bottom <= f32::from(HEIGHT));
}

fn assert_drawn_exactly_in(letters: &[Rect], mask: &[u8]) {
    let mut pixels = (0..HEIGHT).flat_map(|y| (0..WIDTH).map(move |x| (x, y)));
    let mut is_covered = vec![false; letters.len()];
    let covered = mask.iter().map(|&covered| covered > 0);
    for (is_drawn, (x, y)) in covered.zip(&mut pixels) {
        let (x, y) = (f32::from(x), f32::from(y));
        let touches = |letter: &Rect| {
            x + 1.0 >= letter.left
                && x <= letter.right
                && y + 1.0 >= letter.top
                && y <= letter.bottom
        };
        if is_drawn {
            let around: Vec<usize> = (0..letters.len())
                .filter(|&at| touches(&letters[at]))
                .collect();
            assert!(!around.is_empty(), "({x}, {y}) is outside every letter");
            for at in around {
                is_covered[at] = true;
            }
        }
    }
    assert!(is_covered.iter().all(|&covered| covered));
}

#[test]
fn text_that_needs_no_fallback_looks_as_if_there_were_none() {
    let fonts = pack(&PACK);
    let texts = [
        "I never thought we would meet again",
        "Extraordinary, isn't it?!",
        "Déjà vu",
        "soft\u{ad}ware",
    ];
    for text in texts {
        let alone = drawn(&[(text, &font())], options(10.0, 60.0));
        assert!(alone.0[0].is_ok());
        assert!(
            alone == drawn(&[(text, &fonts)], options(10.0, 60.0)),
            "{text}"
        );
    }
}

#[test]
fn lines_are_as_tall_as_the_tallest_font_in_the_text() {
    let region = rectangle(100.0, 256.0);
    let line_step = |text| {
        let layout = fit(&region, text, &pack(&PACK), &options(40.0, 40.0)).unwrap();
        assert_eq!(layout.lines.len(), 2);
        layout.lines[1].glyphs[0].y - layout.lines[0].glyphs[0].y
    };
    let gap = 2.0;
    let expected = KOREAN_LINE_HEIGHT * 40.0 + gap;
    assert!((expected..expected + 1.0).contains(&line_step("HELL 안녕")));
    assert!(line_step("HELL YOU") < expected - 5.0);
}
