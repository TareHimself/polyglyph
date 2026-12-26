//! The language codes that words can be split for.

mod common;

use common::{font, options};
use polyglyph::{FitOptions, Lang, Region, fit, hyphenation_language, supports_hyphenation};

const SUPPORTED: &str = "af as be bg bn ca cs da de el en es et fi fr gl gu hi hr hu is it ka kn ku la \
    lt ml mn mr nb nl nn no or pa pl pt ru sa sk sl sq sr sv ta te tk tr uk";
const NOT_CODES: [&str; 14] = [
    "", "d", "DE", "De", "deu", "de-DE", "en-US", "de ", " d", "english", "é", "日本", "😀", "\0\0",
];

fn two_letter_codes() -> impl Iterator<Item = String> {
    ('a'..='z').flat_map(|first| ('a'..='z').map(move |second| format!("{first}{second}")))
}

fn lines(word: &str, language: Option<Lang>) -> Vec<String> {
    let corners = [(0.0, 0.0), (110.0, 0.0), (110.0, 400.0), (0.0, 400.0)];
    let region = Region::from_polygon(&corners).unwrap();
    let options = FitOptions {
        hyphenate: language,
        ..options(20.0, 20.0)
    };
    let layout = fit(&region, word, &font(), &options).unwrap();
    layout.lines.into_iter().map(|line| line.text).collect()
}

#[test]
fn only_codes_with_hyphenation_rules_are_supported() {
    let supported: Vec<String> = two_letter_codes()
        .filter(|code| supports_hyphenation(code))
        .collect();
    assert_eq!(supported.join(" "), SUPPORTED);
    for text in NOT_CODES {
        assert!(!supports_hyphenation(text), "{text:?}");
    }
}

#[test]
fn a_supported_code_gives_the_language_that_splits_words() {
    let german = lines("Schreibmaschine", hyphenation_language("de"));
    assert_eq!(german, ["Schreibma-", "schine"]);
    let english = lines("Schreibmaschine", hyphenation_language("en"));
    assert_eq!(english, ["Schreibmas-", "chine"]);
    for code in two_letter_codes() {
        let language = hyphenation_language(&code);
        assert_eq!(language.is_some(), supports_hyphenation(&code), "{code}");
    }
}
