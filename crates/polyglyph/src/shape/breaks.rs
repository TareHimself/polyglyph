use hypher::Lang;

/// The language for an ISO 639-1 code: two lowercase letters such as `"de"`, not `"de-DE"` or `"deu"`.
///
/// `None` when Polyglyph does not know where words of that language may split.
#[must_use]
pub fn hyphenation_language(code: &str) -> Option<Lang> {
    code.as_bytes().try_into().ok().and_then(Lang::from_iso)
}

/// Whether [`hyphenation_language`] knows a language for this ISO 639-1 code.
#[must_use]
pub fn supports_hyphenation(code: &str) -> bool {
    hyphenation_language(code).is_some()
}

/// The byte positions where a word may continue on the next line.
pub(super) fn break_points(word: &str, lang: Lang) -> Vec<usize> {
    let mut points: Vec<usize> = letter_groups(word)
        .flat_map(|(start, group)| syllable_ends(group, lang).map(move |end| start + end))
        .chain(after_inner_hyphens(word))
        .collect();
    points.sort_unstable();
    points
}

/// Punctuation is left out, because hypher would count it as letters of the last syllable.
fn letter_groups(word: &str) -> impl Iterator<Item = (usize, &str)> {
    let is_other = |letter: char| !letter.is_alphabetic();
    word.split_inclusive(is_other).scan(0, move |end, chunk| {
        let start = *end;
        *end += chunk.len();
        Some((start, chunk.trim_end_matches(is_other)))
    })
}

fn syllable_ends(group: &str, lang: Lang) -> impl Iterator<Item = usize> {
    hypher::hyphenate(group, lang)
        .scan(0, |end, syllable| {
            *end += syllable.len();
            Some(*end)
        })
        .filter(|&end| end < group.len())
}

fn after_inner_hyphens(word: &str) -> impl Iterator<Item = usize> {
    word.match_indices('-')
        .filter(|&(at, _)| {
            word[..at].ends_with(char::is_alphanumeric)
                && word[at + 1..].starts_with(char::is_alphanumeric)
        })
        .map(|(at, _)| at + 1)
}
