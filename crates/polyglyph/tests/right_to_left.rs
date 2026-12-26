//! Arabic and Hebrew, alone and mixed with English, in rows and in columns.
#![cfg(feature = "render")]

mod blank;
mod common;
mod drawn;
mod letters;
mod tables;

use blank::with_blank;
use common::{FONT, font, options, pack};
use drawn::{Corners, SIDE, assert_draws_only_inside, oval, rectangle, shapes};
use harfrust::{Buffer, Direction as Shaping, ShapeOptions, ShaperFont};
use letters::{Rect, around, letter_boxes, texts};
use polyglyph::{
    ColumnAlign, Direction, FitError, FitOptions, FontPack, Glyph, HorizontalAlign, Layout, Line,
    OutlineWidth, Region, SizeHit, VerticalAlign, fit,
};
use tables::glyph_id;

const ARABIC: &[u8] = include_bytes!("fonts/NotoSansArabic-Cut.ttf");
const HEBREW: &[u8] = include_bytes!("fonts/NotoSansHebrew-Cut.ttf");
const JAPANESE: &[u8] = include_bytes!("fonts/NotoSansJP-Cut.ttf");
const KOREAN: &[u8] = include_bytes!("fonts/NotoSansKR-Cut.ttf");
const RIGHT_TO_LEFT: Direction = Direction::RightToLeft;
const LEFT_TO_RIGHT: Direction = Direction::LeftToRight;
const COLUMNS: Direction = Direction::Columns(ColumnAlign::SameHeight);
const SIZE: f32 = 20.0;

fn directed(smallest: f32, largest: f32, direction: Direction) -> FitOptions {
    FitOptions {
        direction,
        ..options(smallest, largest)
    }
}

fn fitted(corners: &Corners, text: &str, fonts: &FontPack, options: &FitOptions) -> Layout {
    let region = Region::from_polygon(corners).unwrap();
    fit(&region, text, fonts, options).unwrap()
}

/// `text` in one line at a fixed size.
fn line(text: &str, fonts: &[&[u8]], direction: Direction) -> Line {
    let corners = match direction {
        Direction::Columns(_) => rectangle(60.0, 900.0),
        LEFT_TO_RIGHT | RIGHT_TO_LEFT => rectangle(900.0, 60.0),
    };
    let options = directed(SIZE, SIZE, direction);
    let mut layout = fitted(&corners, text, &pack(fonts), &options);
    assert_eq!(layout.lines.len(), 1, "{text}");
    layout.lines.remove(0)
}

fn boxes(line: Line, fonts: &[&'static [u8]]) -> Vec<Rect> {
    let layout = Layout {
        size: SIZE,
        size_hit: SizeHit::Max,
        lines: vec![line],
    };
    letter_boxes(&layout, fonts)
}

/// The letters of a line as they are drawn, without spaces. Brackets are named by their shape.
fn seen(line: &Line, font: &'static [u8]) -> String {
    let letters = line.text.chars().chain("()[]“”".chars());
    let known: Vec<(u32, char)> = letters
        .map(|letter| (glyph_id(font, letter), letter))
        .collect();
    let glyphs = line.glyphs.iter().map(|glyph| {
        let letter = known.iter().find(|(id, _)| *id == glyph.id);
        letter.unwrap().1
    });
    glyphs.collect()
}

fn hebrew(text: &str, direction: Direction) -> String {
    let line = line(text, &[HEBREW], direction);
    assert!(line.glyphs.iter().map(|glyph| glyph.x).is_sorted());
    assert_eq!(line.text, text);
    seen(&line, HEBREW)
}

fn reversed(text: &str) -> String {
    let letters = text.chars().rev();
    letters.filter(|letter| *letter != ' ').collect()
}

/// The glyphs of joined Arabic letters from left to right, from the font itself.
fn joined(word: &str) -> Vec<u32> {
    let face = harfrust::Font::new(ARABIC, 0).unwrap();
    let mut buffer = Buffer::new();
    buffer.push_str(word);
    buffer.set_direction(Shaping::RightToLeft);
    buffer.guess_segment_properties();
    harfrust::shape(&ShaperFont::new(&face), &mut buffer, ShapeOptions::new()).unwrap();
    let glyphs = buffer.glyph_infos().iter();
    glyphs.map(|info| info.glyph_id).collect()
}

fn ids(glyphs: &[Glyph]) -> Vec<u32> {
    glyphs.iter().map(|glyph| glyph.id).collect()
}

#[test]
fn words_and_marks_are_read_from_the_right() {
    let text = "שלום חבר שלי! מה שלומך היום?";
    let options = directed(5.0, 60.0, RIGHT_TO_LEFT);
    let layout = fitted(&oval(), text, &pack(&[HEBREW]), &options);
    assert!(layout.lines.len() > 2);
    assert_eq!(texts(&layout).join(" "), text);
    for line in &layout.lines {
        assert_eq!(seen(line, HEBREW), reversed(&line.text));
        assert!(line.glyphs.iter().map(|glyph| glyph.x).is_sorted());
    }

    let words = ["مرحبا", "يا", "صديقي!", "كيف", "حالك", "اليوم؟"];
    let layout = fitted(&oval(), &words.join(" "), &pack(&[ARABIC]), &options);
    assert!(layout.lines.len() > 2);
    let mut words = words.into_iter();
    for line in &layout.lines {
        let count = line.text.split(' ').count();
        let in_line: Vec<&str> = words.by_ref().take(count).collect();
        assert_eq!(line.text, in_line.join(" "));
        let expected: Vec<u32> = in_line.into_iter().rev().flat_map(joined).collect();
        assert_eq!(ids(&line.glyphs), expected);
    }
}

#[test]
fn english_names_and_numbers_stay_readable() {
    let cases = [
        ("ל-John", "John-ל"),
        ("ב-12:30", "12:30-ב"),
        ("John הלך.", ".ךלהJohn"),
        ("פגש את Mary Jane, ב-12:30.", ".12:30-ב,MaryJaneתאשגפ"),
        ("רק 50% או 3.5 או 555-1234", "555-1234וא3.5וא50%קר"),
        ("Hello, world!", "!Hello,world"),
    ];
    for (text, expected) in cases {
        assert_eq!(hebrew(text, RIGHT_TO_LEFT), expected, "{text}");
    }
}

#[test]
fn numbers_after_arabic_follow_the_unicode_rules_and_a_mark_changes_them() {
    let plain = |text: &str| -> Vec<u32> {
        let letters = text.chars();
        letters.map(|letter| glyph_id(ARABIC, letter)).collect()
    };
    let word = "خصم";
    let mark = '\u{200e}';
    let cases = [
        (format!("{word} 50%"), "%50"),
        (format!("{word} 555-1234"), "1234-555"),
        (format!("{word} {mark}555-1234"), "555-1234"),
        (format!("{word} ١٢٣"), "١٢٣"),
    ];
    for (text, number) in cases {
        let line = line(&text, &[ARABIC], RIGHT_TO_LEFT);
        let mut shown = ids(&line.glyphs);
        shown.retain(|&id| id != glyph_id(ARABIC, mark) && id != glyph_id(ARABIC, ' '));
        assert_eq!(shown, [plain(number), joined(word)].concat(), "{text}");
    }
}

#[test]
fn a_quote_inside_left_to_right_text_is_read_from_the_right() {
    let cases = [
        ("He said שלום לך חבר and left!", "Hesaidרבחךלםולשandleft!"),
        ("He said “שלום לך”.", "Hesaid“ךלםולש”."),
        ("Room ב-12:30, OK", "Room12:30-ב,OK"),
        ("שלום לך!", "ךלםולש!"),
    ];
    for (text, expected) in cases {
        assert_eq!(hebrew(text, LEFT_TO_RIGHT), expected, "{text}");
    }
}

#[test]
fn start_is_the_right_side_and_end_is_the_left_side() {
    let sides = [
        (HorizontalAlign::Start, 1.0),
        (HorizontalAlign::Center, 0.5),
        (HorizontalAlign::End, 0.0),
    ];
    let text = "שלום! מה שלומך היום חבר יקר?";
    for (horizontal, share) in sides {
        let options = FitOptions {
            horizontal,
            ..directed(SIZE, SIZE, RIGHT_TO_LEFT)
        };
        let layout = fitted(&rectangle(130.0, 200.0), text, &pack(&[HEBREW]), &options);
        assert!(layout.lines.len() > 1);
        for line in &layout.lines {
            let alone = Layout {
                lines: vec![line.clone()],
                ..layout.clone()
            };
            let drawn = around(&letter_boxes(&alone, &[HEBREW]));
            let spare = 130.0 - (drawn.right - drawn.left);
            assert!(spare > 5.0);
            assert!((drawn.left - share * spare).abs() < 0.6, "{drawn:?}");
        }
    }
}

#[test]
fn brackets_and_quotes_open_and_close_on_the_correct_sides() {
    let cases = [
        ("הוא (לא) בא", RIGHT_TO_LEFT, "אב(אל)אוה"),
        ("[שלום]", RIGHT_TO_LEFT, "[םולש]"),
        ("אמר (John) היום", RIGHT_TO_LEFT, "םויה(John)רמא"),
        ("(John)", RIGHT_TO_LEFT, "(John)"),
        ("yes (לא!)", LEFT_TO_RIGHT, "yes(אל!)"),
    ];
    for (text, direction, expected) in cases {
        assert_eq!(hebrew(text, direction), expected, "{text}");
    }
}

#[test]
fn nothing_is_drawn_outside_the_shape() {
    let packs = [
        pack(&[ARABIC, HEBREW, JAPANESE]),
        pack(&[FONT, HEBREW, ARABIC, JAPANESE]),
    ];
    let texts = [
        "مرحبا يا صديقي! كيف حالك (اليوم) John؟",
        "שלום unbelievable חבר, ב-12:30 וְשָׁלוֹם!",
        "He said שלום لكم “today” 50%",
    ];
    let vertical = [
        VerticalAlign::Top,
        VerticalAlign::Center,
        VerticalAlign::Bottom,
    ];
    let horizontal = [
        HorizontalAlign::Start,
        HorizontalAlign::Center,
        HorizontalAlign::End,
    ];
    for (at, corners) in shapes().iter().enumerate() {
        for (text_at, text) in texts.into_iter().enumerate() {
            for (way, direction) in [RIGHT_TO_LEFT, LEFT_TO_RIGHT, COLUMNS]
                .into_iter()
                .enumerate()
            {
                let options = FitOptions {
                    vertical: vertical[(at + text_at) % 3],
                    horizontal: horizontal[(at + way) % 3],
                    outline: OutlineWidth::percent([0.0, 9.0][(text_at + way) % 2]).unwrap(),
                    ..directed(4.0, 50.0, direction)
                };
                assert_draws_only_inside(corners, text, &packs[(at + way) % 2], options);
            }
        }
    }
}

#[test]
fn arabic_letters_join_also_where_the_font_changes() {
    let word = "محمد";
    let alone: Vec<u32> = word
        .chars()
        .map(|letter| glyph_id(ARABIC, letter))
        .collect();
    let whole = line(word, &[ARABIC], RIGHT_TO_LEFT);
    assert_eq!(ids(&whole.glyphs), joined(word));
    assert!(ids(&whole.glyphs).iter().all(|id| !alone[..3].contains(id)));

    let without_ha = with_blank(ARABIC, &[alone[1], joined(word)[2]]);
    let without_mim = with_blank(ARABIC, &[alone[0], joined(word)[3]]);
    for direction in [RIGHT_TO_LEFT, LEFT_TO_RIGHT, COLUMNS] {
        let text = format!("{word}!");
        let expected = line(&text, &[ARABIC], direction).glyphs;
        let mixed = line(&text, &[&without_ha, &without_mim], direction).glyphs;
        let of_letters = expected
            .iter()
            .zip(&mixed)
            .filter(|(glyph, _)| glyph.id != glyph_id(ARABIC, '!'));
        let fonts: Vec<usize> = of_letters.map(|(_, glyph)| glyph.font).collect();
        assert_eq!(fonts, [0, 0, 1, 0]);
        assert_eq!(ids(&mixed), ids(&expected));
        for (mixed, expected) in mixed.iter().zip(&expected) {
            let moved = (mixed.x - expected.x).abs() + (mixed.y - expected.y).abs();
            assert!(moved < 0.01, "{mixed:?} {expected:?}");
        }
    }
}

#[test]
fn words_in_a_column_are_turned_and_read_in_the_right_order() {
    let files = [JAPANESE, HEBREW, ARABIC];
    let down = |text: &str| {
        let line = line(text, &files, COLUMNS);
        assert_eq!(line.text, text);
        let glyphs = line.glyphs.clone();
        let boxes = boxes(line, &files);
        let middles = boxes.iter().map(|rect| rect.top + rect.bottom);
        assert!(middles.is_sorted(), "{text}");
        glyphs
    };
    let glyphs = down("彼は שלום חבר と言う");
    let turned: Vec<bool> = glyphs.iter().map(|glyph| glyph.turned).collect();
    assert_eq!(
        turned,
        [vec![false; 2], vec![true; 7], vec![false; 3]].concat()
    );
    let expected: Vec<u32> = "רבחםולש".chars().map(|c| glyph_id(HEBREW, c)).collect();
    assert_eq!(ids(&glyphs[2..9]), expected);

    let glyphs = down("彼は مرحبا يا と言う");
    let expected = [joined("يا"), joined("مرحبا")].concat();
    assert_eq!(ids(&glyphs[2..2 + expected.len()]), expected);

    for text in ["彼א言", "彼ا言"] {
        let turned: Vec<bool> = down(text).iter().map(|glyph| glyph.turned).collect();
        assert_eq!(turned, [false, true, false], "{text}");
    }
    let glyphs = down("彼は ל-John と");
    let shown = &glyphs[2..8];
    let name = "-John".chars().map(|letter| glyph_id(JAPANESE, letter));
    let expected: Vec<u32> = [glyph_id(HEBREW, 'ל')].into_iter().chain(name).collect();
    assert_eq!(ids(shown), expected);
    assert!(shown.iter().all(|glyph| glyph.turned));
}

#[test]
fn a_split_english_word_has_its_hyphen_at_the_right() {
    let options = directed(SIZE, SIZE, RIGHT_TO_LEFT);
    let text = "זה unbelievable מאוד";
    let layout = fitted(&rectangle(100.0, 200.0), text, &pack(&[HEBREW]), &options);
    let split = layout.lines.iter().find(|line| line.text.ends_with('-'));
    let split = split.unwrap();
    let piece = split.text.strip_prefix("זה ").unwrap_or(&split.text);
    assert!(seen(split, HEBREW).starts_with(piece), "{split:?}");
}

#[test]
fn a_text_that_cannot_be_set_says_why() {
    let options = directed(20.0, 30.0, RIGHT_TO_LEFT);
    let error = |width, height, text| {
        let region = Region::from_polygon(&rectangle(width, height)).unwrap();
        fit(&region, text, &pack(&[HEBREW]), &options).unwrap_err()
    };
    assert_eq!(error(50.0, 50.0, " \u{200f}"), FitError::EmptyText);
    let long = "שלום חבר שלי מה שלומך";
    assert_eq!(error(50.0, 50.0, long), FitError::TooLongAtMinSize);
    assert_eq!(error(90.0, 10.0, "שלום"), FitError::RegionTooSmall);
    let missing = FitError::MissingGlyphs(vec!['ب', 'م']);
    assert_eq!(error(50.0, 50.0, "שלום مب"), missing);
}

#[test]
fn a_right_to_left_layout_mirrors_english_text_only_in_its_order() {
    let region = f32::from(SIDE);
    let text = "I never thought we would meet again";
    let options = |direction| directed(5.0, 60.0, direction);
    let corners = rectangle(region, region / 2.0);
    let [left, right] = [LEFT_TO_RIGHT, RIGHT_TO_LEFT]
        .map(|direction| fitted(&corners, text, &font(), &options(direction)));
    assert_eq!(left, right);
    let drawn: Rect = around(&letter_boxes(&right, &[FONT]));
    assert!(drawn.left >= 0.0 && drawn.right <= region);
}

#[test]
fn a_line_with_only_invisible_marks_has_a_place() {
    let narrow_top = vec![
        (90.0, 0.0),
        (110.0, 0.0),
        (110.0, 90.0),
        (200.0, 90.0),
        (200.0, 180.0),
        (0.0, 180.0),
        (0.0, 90.0),
        (90.0, 90.0),
    ];
    let options = FitOptions {
        vertical: VerticalAlign::Top,
        ..directed(SIZE, SIZE, RIGHT_TO_LEFT)
    };
    let layout = fitted(&narrow_top, "\u{200f} שלום", &pack(&[HEBREW]), &options);
    assert!(layout.lines.len() > 1);
    let glyphs = layout.lines.iter().flat_map(|line| &line.glyphs);
    for glyph in glyphs {
        assert!((0.0..=200.0).contains(&glyph.x), "{glyph:?}");
    }
}

#[test]
fn a_mark_between_words_in_a_column_looks_as_it_does_beside_japanese() {
    let files = [JAPANESE, HEBREW, KOREAN];
    let mirrored = [('「', '」'), ('」', '「'), ('（', '）'), ('）', '（')];
    // The drawn boxes of the marks after `before`, measured from the first letter 天.
    let marks_after = |before: &str, marks: &str, after: &str| -> Vec<[f32; 3]> {
        let line = line(&format!("天{before}{marks}{after}天"), &files, COLUMNS);
        let boxes = boxes(line, &files);
        let first = 1 + after.trim().chars().count();
        let marks = &boxes[first..first + marks.chars().count()];
        let from_first = |mark: &Rect| {
            let left = mark.left - boxes[0].left;
            [left, mark.right - boxes[0].left, mark.bottom - mark.top]
        };
        marks.iter().map(from_first).collect()
    };
    for marks in [
        "、", "。", "♥", "！", "!?", "？！", "…", "“", "”", "「", "」", "（", "）",
    ] {
        let same = |letter| mirrored.iter().find(|(mark, _)| *mark == letter);
        let shown: String = marks
            .chars()
            .map(|c| same(c).map_or(c, |pair| pair.1))
            .collect();
        let expected = marks_after("", &shown, "");
        for (before, after) in [("שלום", "חבר"), ("שלום ", " חבר"), ("א", "ב")] {
            let lies_with_the_word = marks == "!?" && !before.ends_with(' ');
            if lies_with_the_word {
                continue;
            }
            let actual = marks_after(before, marks, after);
            for (actual, expected) in actual.iter().zip(&expected) {
                let is_same = actual
                    .iter()
                    .zip(expected)
                    .all(|(a, b)| (a - b).abs() < 0.15 * SIZE);
                assert!(is_same, "{before}{marks}{after}: {actual:?} {expected:?}");
            }
        }
    }
}
