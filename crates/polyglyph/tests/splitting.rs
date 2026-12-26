mod blocks;
mod common;
mod letters;
mod tables;

use blocks::{SIZE, block_options, blocks};
use common::{FONT, font, options};
use letters::{around, letter_boxes, texts};
use polyglyph::{FitOptions, Font, FontPack, Layout, Region, SizeHit, fit};
use tables::{curves_of, glyph_id};

fn lines_in(width: f32, text: &str) -> Vec<String> {
    let corners = [(0.0, 0.0), (width, 0.0), (width, 400.0), (0.0, 400.0)];
    let region = Region::from_polygon(&corners).unwrap();
    let layout = fit(&region, text, &font(), &options(20.0, 20.0)).unwrap();
    texts(&layout).into_iter().map(String::from).collect()
}

fn width_of(text: &str) -> f32 {
    let corners = [(0.0, 0.0), (2000.0, 0.0), (2000.0, 100.0), (0.0, 100.0)];
    let region = Region::from_polygon(&corners).unwrap();
    let layout: Layout = fit(&region, text, &font(), &options(20.0, 20.0)).unwrap();
    let drawn = around(&letter_boxes(&layout, &[FONT]));
    (drawn.right - drawn.left + 3.0).ceil()
}

#[test]
fn a_word_that_fits_on_the_next_line_moves_there_whole() {
    let width = width_of("COMPLETELY");
    assert_eq!(lines_in(width, "THAT COMPLETELY"), ["THAT", "COMPLETELY"]);
}

#[test]
fn a_word_too_wide_for_any_line_fills_the_current_line_first() {
    let lines = lines_in(width_of("IT IS UNBE"), "IT IS UNBELIEVABLE");
    assert!(
        lines[0].starts_with("IT IS UN") && lines[0].ends_with('-'),
        "{lines:?}"
    );
}

#[test]
fn a_long_word_can_split_more_than_once() {
    let lines = lines_in(width_of("UNBE-"), "UNBELIEVABLE");
    assert!(lines.len() > 2, "{lines:?}");
    assert_eq!(lines.concat().replace('-', ""), "UNBELIEVABLE");
}

#[test]
fn a_word_with_a_hyphen_splits_there_without_a_second_one() {
    assert_eq!(
        lines_in(width_of("KNOWN"), "WELL-KNOWN"),
        ["WELL-", "KNOWN"]
    );
}

#[test]
fn punctuation_does_not_count_as_letters_of_the_last_piece() {
    let lines = lines_in(width_of("REALI-"), "REALITY!!!");
    let last_piece = lines.last().unwrap().trim_end_matches('!');
    assert!(lines.len() > 1 && last_piece.len() >= 3, "{lines:?}");
}

#[test]
fn a_word_moves_down_when_a_narrow_line_would_stay_empty() {
    let wide = width_of("UNBELIEVABLE");
    let region = blocks(&[wide, width_of("AM"), wide]);
    let whole_words = FitOptions {
        hyphenate: None,
        ..block_options(SIZE)
    };
    let layout = fit(&region, "I AM UNBELIEVABLE", &font(), &whole_words).unwrap();
    assert_eq!(layout.size_hit, SizeHit::Max);
    assert_eq!(texts(&layout), ["I", "AM", "UNBELIEVABLE"]);
}

#[test]
fn a_piece_gets_shorter_when_the_rest_would_not_fit_below() {
    let wide = width_of("UNBELIEV-");
    let region = blocks(&[wide, width_of("BE-"), wide]);
    let layout = fit(&region, "UNBELIEVABLE", &font(), &block_options(SIZE)).unwrap();
    assert_eq!(layout.size_hit, SizeHit::Max);
    assert_eq!(texts(&layout), ["UN-", "BE-", "LIEVABLE"]);
}

/// The test font with a hyphen four times as wide as the font size.
fn font_with_a_wide_hyphen() -> FontPack {
    let mut bytes = FONT.to_vec();
    let face = harfrust::Font::new(FONT, 0).unwrap();
    let right_edge = curves_of(FONT, glyph_id(FONT, '-')) + 6;
    bytes[right_edge..right_edge + 2].copy_from_slice(&(4 * face.units_per_em()).to_be_bytes());
    Font::from_bytes(bytes, 0).unwrap().into()
}

#[test]
fn a_word_fits_whole_where_a_piece_with_a_wide_hyphen_would_not() {
    let region = blocks(&[width_of("WONDERFUL"); 2]);
    let font = font_with_a_wide_hyphen();
    let layout = fit(&region, "WONDERFUL DAY", &font, &block_options(SIZE)).unwrap();
    assert_eq!(layout.size_hit, SizeHit::Max);
    assert_eq!(texts(&layout), ["WONDERFUL", "DAY"]);
}
