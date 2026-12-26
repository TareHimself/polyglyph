use super::column::ColumnPart;
use super::order::Reading;
use super::pack::{Stretch, cut};
use super::posture::{Piece, Posture, cut_pieces, from_right_to_left, is_all_turned, pieces};
use super::run::{InText, RunPart};
use super::{FontPack, Run};
use unicode_bidi::Level;

/// Whether the lines of a text are rows or columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LineFlow {
    /// Read from the side that the level says.
    Rows(Level),
    Columns,
}

impl LineFlow {
    pub(super) fn base_level(self) -> Level {
        match self {
            Self::Rows(level) => level,
            Self::Columns => Level::ltr(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Setting {
    Row,
    /// Every letter picks its own posture.
    Column,
    /// The whole text lies on its side, so a column is a row that is turned.
    TurnedColumn,
}

/// Shapes every piece of one text the same way.
#[derive(Clone, Copy)]
pub(super) struct Shaper<'a> {
    pub(super) fonts: &'a FontPack,
    /// A share of the font size.
    outline: f32,
    setting: Setting,
}

impl<'a> Shaper<'a> {
    pub(super) fn new(text: &str, fonts: &'a FontPack, outline: f32, flow: LineFlow) -> Self {
        let setting = match flow {
            LineFlow::Rows(_) => Setting::Row,
            LineFlow::Columns if is_all_turned(text) => Setting::TurnedColumn,
            LineFlow::Columns => Setting::Column,
        };
        Self {
            fonts,
            outline,
            setting,
        }
    }

    /// How the letters of a whole word are set in a column. Rows need no pieces.
    pub(super) fn pieces(&self, word: &str) -> Vec<Piece> {
        match self.setting {
            Setting::Row => Vec::new(),
            Setting::Column => pieces(word),
            Setting::TurnedColumn => vec![turned(word)],
        }
    }

    pub(super) fn run(
        &self,
        text: &str,
        stretches: &[Stretch],
        pieces: &[Piece],
        readings: &[Reading],
    ) -> Run {
        let parts = readings.iter().map(|reading| {
            let part = self.part(text, stretches, pieces, reading);
            part.with_outline(self.outline)
        });
        Run {
            parts: parts.collect(),
        }
    }

    fn part(
        &self,
        text: &str,
        stretches: &[Stretch],
        pieces: &[Piece],
        reading: &Reading,
    ) -> RunPart {
        let Reading { level, range } = reading;
        let mut stretches = cut(stretches, range);
        if level.is_rtl() {
            stretches.reverse();
        }
        let letters = InText {
            text,
            range: range.clone(),
        };
        match self.setting {
            Setting::Row => {
                let mut part = RunPart::empty(*level);
                for stretch in stretches {
                    part.add(self.fonts, stretch.font, &letters.part(&stretch.range));
                }
                part
            }
            Setting::Column | Setting::TurnedColumn => {
                let mut pieces = cut_pieces(pieces, range, range.len());
                if level.is_rtl() {
                    pieces = from_right_to_left(&pieces, letters.letters());
                }
                ColumnPart::shaped(self.fonts, &letters, &stretches, &pieces, *level)
            }
        }
    }

    pub(super) fn symbol(&self, symbol: &str) -> Run {
        let range = 0..symbol.len();
        let stretch = Stretch {
            font: self.fonts.font_for(symbol),
            range: range.clone(),
        };
        let level = Level::ltr();
        self.run(
            symbol,
            &[stretch],
            &[turned(symbol)],
            &[Reading { level, range }],
        )
    }

    /// From one line to the next, as a share of the font size. A column is as wide as one cell.
    pub(super) fn line_height(&self, fonts_used: impl Iterator<Item = usize>) -> f32 {
        match self.setting {
            Setting::Row => fonts_used
                .map(|font| self.fonts.font(font).line_height())
                .fold(0.0, f32::max),
            Setting::Column | Setting::TurnedColumn => 1.0,
        }
    }
}

fn turned(text: &str) -> Piece {
    Piece {
        posture: Posture::Turned,
        range: 0..text.len(),
    }
}
