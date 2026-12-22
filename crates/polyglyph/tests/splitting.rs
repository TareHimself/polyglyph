mod blocks;
mod common;
mod letters;

use blocks::{block_options, blocks};
use common::{FONT, font, options};
use letters::{around, letter_boxes, texts};
use polyglyph::{FitOptions, Font, Layout, Region, SizeHit, fit};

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
    let drawn = around(&letter_boxes(&layout));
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
        ..block_options()
    };
    let layout = fit(&region, "I AM UNBELIEVABLE", &font(), &whole_words).unwrap();
    assert_eq!(layout.size_hit, SizeHit::Max);
    assert_eq!(texts(&layout), ["I", "AM", "UNBELIEVABLE"]);
}

#[test]
fn a_piece_gets_shorter_when_the_rest_would_not_fit_below() {
    let wide = width_of("UNBELIEV-");
    let region = blocks(&[wide, width_of("BE-"), wide]);
    let layout = fit(&region, "UNBELIEVABLE", &font(), &block_options()).unwrap();
    assert_eq!(layout.size_hit, SizeHit::Max);
    assert_eq!(texts(&layout), ["UN-", "BE-", "LIEVABLE"]);
}

/// The test font with a hyphen four times as wide as the font size.
fn font_with_a_wide_hyphen() -> Font {
    let mut bytes = FONT.to_vec();
    let read = |bytes: &[u8], at: usize, count: usize| {
        let digits = bytes[at..at + count].iter();
        digits.fold(0, |value, &byte| value << 8 | usize::from(byte))
    };
    let table = |tag: &[u8]| {
        let record = FONT[12..].chunks(16).find(|record| record.starts_with(tag));
        read(record.unwrap(), 8, 4)
    };
    let row = Region::from_polygon(&[(0.0, 0.0), (90.0, 0.0), (0.0, 90.0)]).unwrap();
    let layout = fit(&row, "-", &font(), &options(20.0, 20.0)).unwrap();
    let hyphen = usize::try_from(layout.lines[0].glyphs[0].id).unwrap();

    let has_long_offsets = read(&bytes, table(b"head") + 50, 2) == 1;
    let offset = if has_long_offsets {
        read(&bytes, table(b"loca") + 4 * hyphen, 4)
    } else {
        2 * read(&bytes, table(b"loca") + 2 * hyphen, 2)
    };
    let units_per_em = u16::try_from(read(&bytes, table(b"head") + 18, 2)).unwrap();
    let right_edge = table(b"glyf") + offset + 6;
    bytes[right_edge..right_edge + 2].copy_from_slice(&(4 * units_per_em).to_be_bytes());
    Font::from_bytes(bytes, 0).unwrap()
}

#[test]
fn a_word_fits_whole_where_a_piece_with_a_wide_hyphen_would_not() {
    let region = blocks(&[width_of("WONDERFUL"); 2]);
    let font = font_with_a_wide_hyphen();
    let layout = fit(&region, "WONDERFUL DAY", &font, &block_options()).unwrap();
    assert_eq!(layout.size_hit, SizeHit::Max);
    assert_eq!(texts(&layout), ["WONDERFUL", "DAY"]);
}
