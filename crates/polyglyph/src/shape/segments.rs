use std::mem;
use std::ops::Range;

use icu_segmenter::LineSegmenter;
use icu_segmenter::options::LineBreakOptions;

use super::letters::is_invisible;

/// The parts of a word that can be on different lines without a hyphen.
///
/// Only Japanese and Chinese letters and marks allow such a break beside them.
pub(super) fn segments(word: &str) -> Vec<Range<usize>> {
    if !word.contains(is_cjk) {
        return vec![Range {
            start: 0,
            end: word.len(),
        }];
    }
    let segmenter = LineSegmenter::new_for_non_complex_scripts(LineBreakOptions::default());
    let ends = segmenter
        .segment_str(word)
        .filter(|&end| end == word.len() || is_beside_cjk(word, end));
    let mut start = 0;
    ends.filter(|&end| end > 0)
        .map(|end| mem::replace(&mut start, end)..end)
        .collect()
}

fn is_beside_cjk(word: &str, at: usize) -> bool {
    let (before, after) = word.split_at(at);
    let before = before.trim_end_matches(is_invisible);
    before.ends_with(is_cjk) || !before.is_empty() && after.starts_with(is_cjk)
}

/// Hangul, circled numbers and unit signs such as ㎏ are left out, because Korean words use them.
fn is_cjk(char: char) -> bool {
    matches!(
        char,
        '\u{2e80}'..='\u{312f}'
            | '\u{3190}'..='\u{31ff}'
            | '\u{3220}'..='\u{3247}'
            | '\u{3280}'..='\u{32b0}'
            | '\u{32c0}'..='\u{32cb}'
            | '\u{32d0}'..='\u{3370}'
            | '\u{337b}'..='\u{337f}'
            | '\u{33e0}'..='\u{33fe}'
            | '\u{3400}'..='\u{4dbf}'
            | '\u{4e00}'..='\u{9fff}'
            | '\u{f900}'..='\u{faff}'
            | '\u{fe30}'..='\u{fe4f}'
            | '\u{ff00}'..='\u{ff9f}'
            | '\u{20000}'..='\u{3ffff}'
    )
}
