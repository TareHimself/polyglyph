use std::ops::Range;

use icu_properties::props::{BidiClass, BidiMirrored, VerticalOrientation};
use icu_properties::{CodePointMapData, CodePointSetData};

use super::letters::{base, letters};
use super::pack::shared;

const CELL_LETTERS: usize = 2;
/// Unicode gives it a vertical form as a quote, but it is mostly inside words, as in don’t.
const APOSTROPHE: char = '’';

/// How letters are set in a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Posture {
    Upright,
    /// A quarter turn clockwise.
    Turned,
    /// Upright in the vertical form of the font, or turned when the font has none.
    VerticalForm,
    /// Upright beside each other in one cell.
    SideBySide,
}

/// Neighboring letters of a word with the same posture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Piece {
    pub(super) posture: Posture,
    pub(super) range: Range<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Upright,
    VerticalForm,
    /// A turned symbol that is not part of a word, such as … or “.
    TurnedAlone,
    Letter,
    /// It never stands, not even alone.
    RightToLeftLetter,
    Digit,
    /// Turned together with the letters and digits beside it, such as % or -.
    Joiner,
    NarrowMark,
    WideMark,
}

impl Kind {
    fn of(letter: &str) -> Self {
        let Some(base) = base(letter) else {
            return Self::Upright;
        };
        match base {
            '!' | '?' => return Self::NarrowMark,
            '！' | '？' => return Self::WideMark,
            '0'..='9' => return Self::Digit,
            APOSTROPHE => return Self::Joiner,
            'ｦ'..='ｯ' | 'ｱ'..='ﾟ' => return Self::Upright,
            'ｰ' => return Self::VerticalForm,
            _ => {}
        }
        match CodePointMapData::<VerticalOrientation>::new().get(base) {
            VerticalOrientation::Rotated if is_right_to_left(base) => Self::RightToLeftLetter,
            VerticalOrientation::Rotated if base.is_alphabetic() => Self::Letter,
            VerticalOrientation::Rotated if joins_words(base) => Self::Joiner,
            VerticalOrientation::Rotated => Self::TurnedAlone,
            VerticalOrientation::TransformedRotated => Self::VerticalForm,
            _ => Self::Upright,
        }
    }

    fn is_mark(self) -> bool {
        matches!(self, Self::NarrowMark | Self::WideMark)
    }

    fn is_letter(self) -> bool {
        matches!(self, Self::Letter | Self::RightToLeftLetter)
    }

    fn is_in_word(self) -> bool {
        self.is_letter() || matches!(self, Self::Digit | Self::Joiner)
    }
}

fn is_right_to_left(letter: char) -> bool {
    let class = CodePointMapData::<BidiClass>::new().get(letter);
    matches!(class, BidiClass::RightToLeft | BidiClass::ArabicLetter)
}

/// Latin-1 symbols, hyphens and currency signs.
fn joins_words(symbol: char) -> bool {
    matches!(symbol, '\0'..='\u{ff}' | '\u{2010}' | '\u{2011}' | '\u{20a0}'..='\u{20cf}')
}

/// Whether all letters of a text lie on their side in a column, as in English.
pub(super) fn is_all_turned(text: &str) -> bool {
    let kinds = || {
        letters(text)
            .into_iter()
            .map(|at| (Kind::of(&text[at.clone()]), at))
    };
    let stands = |(kind, at): (Kind, Range<usize>)| {
        !kind.is_letter() && base(&text[at]).is_some_and(char::is_alphabetic)
    };
    kinds().any(|(kind, _)| kind.is_letter()) && !kinds().any(stands)
}

/// Splits `word` into pieces that are set the same way, from its start to its end.
pub(super) fn pieces(word: &str) -> Vec<Piece> {
    let letters: Vec<(Kind, Range<usize>)> = letters(word)
        .into_iter()
        .map(|at| (Kind::of(&word[at.clone()]), at))
        .collect();
    let mut pieces: Vec<Piece> = Vec::new();
    let mut rest = letters.as_slice();
    while let Some((posture, count)) = next_piece(rest) {
        let range = rest[0].1.start..rest[count - 1].1.end;
        match pieces.last_mut() {
            Some(last) if last.posture == posture && posture != Posture::SideBySide => {
                last.range.end = range.end;
            }
            _ => pieces.push(Piece { posture, range }),
        }
        rest = &rest[count..];
    }
    pieces
}

/// The pieces inside `range`, counted from its start. A hyphen after the letters is turned.
pub(super) fn cut_pieces(pieces: &[Piece], range: &Range<usize>, text_len: usize) -> Vec<Piece> {
    let inside = pieces.iter().filter_map(|piece| {
        let posture = piece.posture;
        shared(&piece.range, range).map(|range| Piece { posture, range })
    });
    let mut inside: Vec<Piece> = inside.collect();
    match inside.last_mut() {
        Some(last) if last.posture == Posture::Turned => last.range.end = text_len,
        _ if range.len() < text_len => inside.push(Piece {
            posture: Posture::Turned,
            range: range.len()..text_len,
        }),
        _ => {}
    }
    inside
}

/// Pieces of `text` that are read from right to left, in the order they are seen from the top.
pub(super) fn from_right_to_left(pieces: &[Piece], text: &str) -> Vec<Piece> {
    let seen = pieces.iter().rev().flat_map(|piece| match piece.posture {
        Posture::Turned | Posture::SideBySide => vec![piece.clone()],
        Posture::Upright | Posture::VerticalForm => letters_from_right_to_left(piece, text),
    });
    seen.collect()
}

/// Every letter of `piece` in a piece of its own. A bracket is turned, because only turned letters are
/// mirrored when they are shaped.
fn letters_from_right_to_left(piece: &Piece, text: &str) -> Vec<Piece> {
    let start = piece.range.start;
    let letters = letters(&text[piece.range.clone()]).into_iter().rev();
    letters
        .map(|at| {
            let range = start + at.start..start + at.end;
            let is_mirrored = |char| CodePointSetData::new::<BidiMirrored>().contains(char);
            let posture = if base(&text[range.clone()]).is_some_and(is_mirrored) {
                Posture::Turned
            } else {
                piece.posture
            };
            Piece { posture, range }
        })
        .collect()
}

/// The posture of the first letters, and how many share it.
fn next_piece(letters: &[(Kind, Range<usize>)]) -> Option<(Posture, usize)> {
    let count_while = |is_right: fn(Kind) -> bool| {
        let kinds = letters.iter().map(|&(kind, _)| kind);
        kinds.take_while(|&kind| is_right(kind)).count()
    };
    let (first, _) = letters.first()?;
    Some(match first {
        Kind::Upright => (Posture::Upright, 1),
        Kind::VerticalForm => (Posture::VerticalForm, 1),
        Kind::TurnedAlone => (Posture::Turned, 1),
        Kind::NarrowMark | Kind::WideMark => match count_while(Kind::is_mark) {
            CELL_LETTERS => (Posture::SideBySide, CELL_LETTERS),
            count => (Posture::Upright, count),
        },
        Kind::Letter | Kind::RightToLeftLetter | Kind::Digit | Kind::Joiner => {
            let with_marks = count_while(|kind| kind.is_in_word() || kind == Kind::NarrowMark);
            word_piece(&letters[..with_marks])
        }
    })
}

/// `letters` start with a letter, digit or joiner. The narrow marks after a turned word lie down with it.
fn word_piece(letters: &[(Kind, Range<usize>)]) -> (Posture, usize) {
    let last = letters.iter().rposition(|(kind, _)| kind.is_in_word());
    let word = &letters[..=last.unwrap_or(0)];
    let all_are = |wanted: Kind| word.iter().all(|&(kind, _)| kind == wanted);
    match word.len() {
        1 if all_are(Kind::Letter) || all_are(Kind::Digit) => (Posture::Upright, 1),
        CELL_LETTERS if all_are(Kind::Digit) => (Posture::SideBySide, CELL_LETTERS),
        count if all_are(Kind::Joiner) => (Posture::Turned, count),
        _ => (Posture::Turned, letters.len()),
    }
}

#[cfg(test)]
mod tests {
    use super::Posture::{SideBySide, Turned, Upright, VerticalForm};
    use super::*;

    #[track_caller]
    fn assert_pieces(word: &str, expected: &[(Posture, &str)]) {
        let pieces = pieces(word);
        let actual: Vec<_> = pieces
            .iter()
            .map(|piece| (piece.posture, &word[piece.range.clone()]))
            .collect();
        assert_eq!(actual, expected, "{word}");
    }

    #[test]
    fn numbers_and_words_beside_japanese_letters() {
        assert_pieces(
            "第12話",
            &[(Upright, "第"), (SideBySide, "12"), (Upright, "話")],
        );
        assert_pieces("5人", &[(Upright, "5人")]);
        assert_pieces("2026年", &[(Turned, "2026"), (Upright, "年")]);
        assert_pieces("3.5%だ", &[(Turned, "3.5%"), (Upright, "だ")]);
        assert_pieces("30°", &[(Turned, "30°")]);
        assert_pieces("don’t", &[(Turned, "don’t")]);
        assert_pieces("cafe\u{301}", &[(Turned, "cafe\u{301}")]);
        assert_pieces("e\u{301}", &[(Upright, "e\u{301}")]);
        assert_pieces("ﾊｲ", &[(Upright, "ﾊｲ")]);
        let long_marks = [
            (Upright, "ｽ"),
            (VerticalForm, "ｰ"),
            (Upright, "ﾊﾟ"),
            (VerticalForm, "ｰ"),
        ];
        assert_pieces("ｽｰﾊﾟｰ", &long_marks);
        assert_pieces("…5人", &[(Turned, "…"), (Upright, "5人")]);
    }

    #[test]
    fn exclamation_and_question_marks() {
        assert_pieces("何!?", &[(Upright, "何"), (SideBySide, "!?")]);
        assert_pieces("！？", &[(SideBySide, "！？")]);
        assert_pieces("！！！", &[(Upright, "！！！")]);
        assert_pieces("OK!?", &[(Turned, "OK!?")]);
        assert_pieces("OK！", &[(Turned, "OK"), (Upright, "！")]);
        assert_pieces("5!?", &[(Upright, "5"), (SideBySide, "!?")]);
        assert_pieces("…!?", &[(Turned, "…"), (SideBySide, "!?")]);
        assert_pieces("...!", &[(Turned, "..."), (Upright, "!")]);
    }

    #[test]
    fn marks_with_a_vertical_form() {
        let expected = [
            (VerticalForm, "「"),
            (Upright, "あ"),
            (VerticalForm, "ー」"),
        ];
        assert_pieces("「あー」", &expected);
        assert_pieces(
            "“OK”",
            &[(VerticalForm, "“"), (Turned, "OK"), (VerticalForm, "”")],
        );
        assert_pieces("、。っ", &[(Upright, "、。っ")]);
    }

    #[test]
    fn arabic_and_hebrew_letters_never_stand() {
        assert_pieces("א", &[(Turned, "א")]);
        assert_pieces("ب!", &[(Turned, "ب!")]);
        assert_pieces("א、ב", &[(Turned, "א"), (Upright, "、"), (Turned, "ב")]);
        assert!(is_all_turned("א 5"));
    }

    #[test]
    fn marks_between_hebrew_words_keep_their_posture_in_the_opposite_order() {
        let word = "א、♥“「!?ב";
        let seen: Vec<_> = from_right_to_left(&pieces(word), word)
            .into_iter()
            .map(|piece| (piece.posture, word[piece.range].to_owned()))
            .collect();
        let expected = [
            (Turned, "ב"),
            (SideBySide, "!?"),
            (Turned, "「"),
            (VerticalForm, "“"),
            (Upright, "♥"),
            (Upright, "、"),
            (Turned, "א"),
        ];
        assert_eq!(seen, expected.map(|(posture, text)| (posture, text.into())));
    }

    #[test]
    fn a_text_is_turned_as_a_whole_only_without_upright_letters() {
        for text in ["No. 12", "OK ♥!?", "Привет 5"] {
            assert!(is_all_turned(text), "{text}");
        }
        for text in ["OKだ", "12", "!?", "A 안녕", "♥", ""] {
            assert!(!is_all_turned(text), "{text}");
        }
    }
}
