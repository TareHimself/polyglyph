use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

/// The letters of a word, each with its accents and the invisible characters after it.
///
/// Invisible characters at the start belong to the first letter.
pub(super) fn letters(word: &str) -> Vec<Range<usize>> {
    let mut letters: Vec<Range<usize>> = Vec::new();
    let mut has_visible = false;
    for (start, cluster) in word.grapheme_indices(true) {
        let end = start + cluster.len();
        let is_visible = !cluster.chars().all(is_invisible);
        match letters.last_mut() {
            Some(last) if !is_visible || !has_visible => last.end = end,
            _ => letters.push(start..end),
        }
        has_visible |= is_visible;
    }
    letters
}

/// The first character that says what kind of letter this is.
pub(super) fn base(letter: &str) -> Option<char> {
    letter.chars().find(|&char| !is_invisible(char))
}

/// Soft hyphens, joiners, direction marks and other characters that never draw anything.
pub(super) fn is_invisible(char: char) -> bool {
    matches!(
        char,
        '\u{ad}'
            | '\u{34f}'
            | '\u{61c}'
            | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{e0000}'..='\u{e0fff}'
    )
}
