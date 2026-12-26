//! Lines of Japanese and Chinese text, and of text in other languages beside it.

mod common;
mod letters;

use common::{FONT, font, options, pack};
use letters::{around, letter_boxes, texts};
use polyglyph::{FitOptions, Layout, Region, VerticalAlign, fit};

const JAPANESE: &[u8] = include_bytes!("fonts/NotoSansJP-Cut.ttf");
const KOREAN: &[u8] = include_bytes!("fonts/NotoSansKR-Cut.ttf");
const WEATHER: &str = "今日はいい天気";
const CHINESE: &str = "你好，世界！今天天气真好。";
const MARKS: [&str; 5] = [
    "「えっ、本当？」と彼は言った。ちょっと待って！",
    "スーパーへ行こう！！「（ちょっと…）」『あーっ』、、。",
    "「「「今日」」」？！？！ショッピングへ、キャー！",
    "我不知道怎么了……“你好”，他道：《今天》（真好）！",
    "今日はOK！「HELLO」とWELL-KNOWNな彼（UNBELIEVABLE）が言った。",
];
const NEVER_FIRST: &str = "、。，．！？：；」』）》”…ーァィゥェォッャュョぁぃぅぇぉっゃゅょ";
const NEVER_LAST: &str = "「『（《“";

fn rectangle(width: f32, height: f32) -> Region {
    Region::from_polygon(&[(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)]).unwrap()
}

fn layout_in(width: f32, text: &str, size: f32) -> Option<Layout> {
    let fonts = pack(&[JAPANESE]);
    fit(&rectangle(width, 900.0), text, &fonts, &options(size, size)).ok()
}

fn layouts_at_every_width(text: &str) -> Vec<Layout> {
    let widths = (20..460_u16).step_by(4).map(f32::from);
    let layouts: Vec<Layout> = widths
        .filter_map(|width| layout_in(width, text, 20.0))
        .collect();
    let most_lines = layouts.iter().map(|layout| layout.lines.len()).max();
    assert!(layouts.len() > 50 && most_lines > Some(3), "{text}");
    layouts
}

#[test]
fn japanese_and_chinese_text_uses_more_lines_to_get_larger() {
    let fonts = pack(&[JAPANESE]);
    for text in [WEATHER, CHINESE] {
        let layout = fit(&rectangle(140.0, 120.0), text, &fonts, &options(5.0, 60.0)).unwrap();
        let lines = texts(&layout);
        assert!(lines.len() > 1, "{lines:?}");
        assert_eq!(lines.concat(), text);
        let one_line = layout_in(2000.0, text, layout.size).unwrap();
        let drawn = around(&letter_boxes(&one_line, &[JAPANESE]));
        assert!(drawn.right - drawn.left > 140.0 * 1.5);
    }
}

#[test]
fn no_line_starts_or_ends_with_a_mark_that_belongs_to_the_other_line() {
    for text in MARKS {
        for layout in layouts_at_every_width(text) {
            let lines = texts(&layout);
            for pair in lines.windows(2) {
                assert!(!pair[0].ends_with(|c| NEVER_LAST.contains(c)), "{lines:?}");
                assert!(
                    !pair[1].starts_with(|c| NEVER_FIRST.contains(c)),
                    "{lines:?}"
                );
            }
        }
    }
}

#[test]
fn a_break_adds_no_hyphen_and_no_space() {
    let text = "今日はOKです 彼のHELLOと 天気";
    let whole = layout_in(2000.0, text, 20.0).unwrap();
    assert_eq!(texts(&whole), [text]);
    for layout in layouts_at_every_width(text) {
        let mut rest = text;
        for line in texts(&layout) {
            rest = rest.trim_start().strip_prefix(line).unwrap();
        }
        assert_eq!(rest, "");
    }

    let beside_each_other = layout_in(2000.0, WEATHER, 20.0).unwrap();
    for pair in beside_each_other.lines[0].glyphs.windows(2) {
        assert!((pair[1].x - pair[0].x - 20.0).abs() < 0.01);
    }
}

#[test]
fn only_a_word_in_other_letters_gets_a_hyphen() {
    let lines = layout_in(110.0, "彼はUNBELIEVABLEだ", 20.0).unwrap();
    let lines = texts(&lines);
    assert!(lines.iter().any(|line| line.ends_with('-')), "{lines:?}");
    let hyphens = lines.iter().filter(|line| line.ends_with('-'));
    for line in hyphens {
        assert!(
            line.trim_end_matches('-')
                .ends_with(|c: char| c.is_ascii_alphabetic())
        );
    }
    assert_eq!(lines.concat().replace('-', ""), "彼はUNBELIEVABLEだ");
}

#[test]
fn an_invisible_character_does_not_stop_a_break() {
    let layout = layout_in(45.0, "天気\u{fe00}OK", 20.0).unwrap();
    assert_eq!(texts(&layout), ["天気\u{fe00}", "OK"]);
}

#[test]
fn an_invisible_character_at_the_start_does_not_take_a_line() {
    let corners = [
        (0.0, 0.0),
        (10.0, 0.0),
        (10.0, 60.0),
        (100.0, 60.0),
        (100.0, 200.0),
        (0.0, 200.0),
    ];
    let region = Region::from_polygon(&corners).unwrap();
    let fonts = pack(&[JAPANESE]);
    let at_top = FitOptions {
        vertical: VerticalAlign::Top,
        ..options(20.0, 20.0)
    };
    let layout_of = |text: &str| fit(&region, text, &fonts, &at_top).unwrap();
    let plain = layout_of(WEATHER);
    let with_invisible = layout_of(&format!("\u{200b}{WEATHER}"));
    assert_eq!(with_invisible.lines.len(), plain.lines.len());
    let bottom = |layout: &Layout| around(&letter_boxes(layout, &[JAPANESE])).bottom;
    assert!((bottom(&with_invisible) - bottom(&plain)).abs() < 0.01);
}

#[test]
fn a_sentence_keeps_its_fonts_when_it_breaks() {
    let fonts = pack(&[FONT, JAPANESE]);
    let sentence = "OK今日はいい天気HELLO";
    for (width, breaks) in [(2000.0, false), (90.0, true)] {
        let region = rectangle(width, 400.0);
        let options = options(20.0, 20.0);
        let layout = fit(&region, &format!("HI {sentence}"), &fonts, &options).unwrap();
        assert_eq!(layout.lines.len() > 3, breaks);
        let glyphs = layout.lines.iter().flat_map(|line| &line.glyphs);
        let used: Vec<usize> = glyphs.map(|glyph| glyph.font).collect();
        assert_eq!(
            used,
            [vec![0; 2], vec![1; sentence.chars().count()]].concat()
        );
    }
}

#[test]
fn korean_breaks_at_spaces_and_after_full_width_marks() {
    let fonts = pack(&[KOREAN, JAPANESE]);
    let lines_of = |text| {
        let region = rectangle(45.0, 200.0);
        let layout = fit(&region, text, &fonts, &options(20.0, 20.0)).ok()?;
        Some(texts(&layout).join("/"))
    };
    assert_eq!(lines_of("안녕 안녕").unwrap(), "안녕/안녕");
    assert_eq!(lines_of("안녕안녕"), None);
    assert_eq!(lines_of("안！녕").unwrap(), "안！/녕");
}

#[test]
fn a_unit_sign_does_not_split_a_korean_word() {
    let fonts = pack(&[KOREAN, JAPANESE]);
    let options = options(20.0, 20.0);
    let fits = |width| fit(&rectangle(width, 200.0), "50㎏안녕", &fonts, &options).is_ok();
    assert!(fits(100.0));
    assert!(!fits(70.0));
}

const SAME_AS_BEFORE: &[(&str, f32, f32, &str)] = &[
    (
        "안녕 사랑 ♥ 안녕! 사랑 HELLO 안녕",
        80.0,
        20.144,
        "안녕 / 사랑 / ♥ 안녕! / 사랑 / HELLO / 안녕",
    ),
    (
        "안녕 사랑 ♥ 안녕! 사랑 HELLO 안녕",
        130.0,
        25.157,
        "안녕 / 사랑 ♥ / 안녕! 사랑 / HELLO / 안녕",
    ),
    (
        "안녕 사랑 ♥ 안녕! 사랑 HELLO 안녕",
        200.0,
        31.417,
        "안녕 사랑 / ♥ 안녕! / 사랑 HELLO / 안녕",
    ),
    (
        "안녕 사랑 ♥ 안녕! 사랑 HELLO 안녕",
        320.0,
        42.538,
        "안녕 사랑 / ♥ 안녕! 사랑 / HELLO 안녕",
    ),
    (
        "안녕(사랑)안녕, 사랑... “안녕” UNBELIEVABLE♥사랑",
        80.0,
        10.988,
        "안녕(사랑)안녕, / 사랑... “안녕” / UNBELIEV- / ABLE♥사랑",
    ),
    (
        "안녕(사랑)안녕, 사랑... “안녕” UNBELIEVABLE♥사랑",
        130.0,
        16.795,
        "안녕(사랑)안녕, / 사랑... “안녕” UN- / BELIEV- / ABLE♥사랑",
    ),
    (
        "안녕(사랑)안녕, 사랑... “안녕” UNBELIEVABLE♥사랑",
        200.0,
        23.677,
        "안녕(사랑)안녕, / 사랑... “안녕” UN- / BELIEV- / ABLE♥사랑",
    ),
    (
        "안녕(사랑)안녕, 사랑... “안녕” UNBELIEVABLE♥사랑",
        320.0,
        33.38,
        "안녕(사랑)안녕, / 사랑... “안녕” UNBE- / LIEVABLE♥사랑",
    ),
    (
        "I never thought we would meet again, not after WELL-KNOWN misunderstandings...what?!",
        80.0,
        12.156,
        "I never / thought we / would meet / again, not / after WELL- / KNOWN mis- / understand- / ings...what?!",
    ),
    (
        "I never thought we would meet again, not after WELL-KNOWN misunderstandings...what?!",
        130.0,
        17.138,
        "I never / thought we / would meet / again, not after / WELL-KNOWN / misunder- / stand- / ings...what?!",
    ),
    (
        "I never thought we would meet again, not after WELL-KNOWN misunderstandings...what?!",
        200.0,
        20.975,
        "I never / thought we would / meet again, not / after WELL-KNOWN / misunderstand- / ings...what?!",
    ),
    (
        "I never thought we would meet again, not after WELL-KNOWN misunderstandings...what?!",
        320.0,
        28.399,
        "I never thought / we would meet again, / not after WELL-KNOWN / misunderstand- / ings...what?!",
    ),
];

fn hexagon(width: f32) -> Region {
    let (left, right) = (width * 0.2, width * 0.8);
    let corners = [
        (left, 0.0),
        (right, 0.0),
        (width, 90.0),
        (right, 180.0),
        (left, 180.0),
        (0.0, 90.0),
    ];
    Region::from_polygon(&corners).unwrap()
}

#[test]
fn korean_and_english_keep_the_layouts_from_before_these_breaks() {
    let with_korean = pack(&[FONT, KOREAN]);
    for &(text, width, size, lines) in SAME_AS_BEFORE {
        let fonts = if text.is_ascii() {
            &font()
        } else {
            &with_korean
        };
        let layout = fit(&hexagon(width), text, fonts, &options(6.0, 50.0)).unwrap();
        assert_eq!(texts(&layout).join(" / "), lines);
        assert!((layout.size - size).abs() < 0.01, "{text} {}", layout.size);
    }
}
