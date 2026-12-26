use std::ops::Range;

use icu_properties::CodePointMapData;
use icu_properties::props;
use unicode_bidi::{BidiClass, BidiDataSource, Level, ParagraphBidiInfo};

use super::pack::shared;

/// Neighboring letters with the same level. Odd levels are read from right to left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Reading {
    pub(super) level: Level,
    pub(super) range: Range<usize>,
}

/// All white space counts as a space, also a line break.
struct SpacesOnly;

impl BidiDataSource for SpacesOnly {
    fn bidi_class(&self, char: char) -> BidiClass {
        if char.is_whitespace() {
            return BidiClass::WS;
        }
        match CodePointMapData::<props::BidiClass>::new().bidi_class(char) {
            BidiClass::B => BidiClass::WS,
            class => class,
        }
    }
}

/// The level of every byte of `text`, by the Unicode rules.
pub(super) fn levels(text: &str, base: Level) -> Vec<Level> {
    ParagraphBidiInfo::new_with_data_source(&SpacesOnly, text, Some(base)).levels
}

pub(super) fn readings(levels: &[Level]) -> Vec<Reading> {
    let mut end = 0;
    let chunks = levels.chunk_by(|a, b| a == b);
    chunks
        .map(|chunk| {
            let start = end;
            end += chunk.len();
            Reading {
                level: chunk[0],
                range: start..end,
            }
        })
        .collect()
}

/// The readings inside `range`, counted from its start. A hyphen after the letters belongs to the last.
pub(super) fn cut_readings(
    readings: &[Reading],
    range: &Range<usize>,
    text_len: usize,
) -> Vec<Reading> {
    let inside = readings.iter().filter_map(|reading| {
        let level = reading.level;
        shared(&reading.range, range).map(|range| Reading { level, range })
    });
    let mut inside: Vec<Reading> = inside.collect();
    if let Some(last) = inside.last_mut() {
        last.range.end = text_len;
    }
    inside
}

/// The order in which pieces with these levels are seen, from left to right.
pub(crate) fn reorder_visual(levels: &[Level]) -> Vec<usize> {
    unicode_bidi::BidiInfo::reorder_visual(levels)
}
