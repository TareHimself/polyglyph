use super::column::ColumnRun;
use super::pack::Stretch;
use super::posture::{Piece, Posture, is_all_turned, pieces};
use super::{FontPack, Run};

/// Whether the lines of a text are rows or columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LineFlow {
    Rows,
    Columns,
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
            LineFlow::Rows => Setting::Row,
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

    pub(super) fn run(&self, text: &str, stretches: &[Stretch], pieces: &[Piece]) -> Run {
        let run = match self.setting {
            Setting::Row => Run::in_row(self.fonts, text, stretches),
            Setting::Column | Setting::TurnedColumn => {
                ColumnRun::shaped(self.fonts, text, stretches, pieces)
            }
        };
        run.with_outline(self.outline)
    }

    pub(super) fn symbol(&self, symbol: &str) -> Run {
        let stretch = Stretch {
            font: self.fonts.font_for(symbol),
            range: 0..symbol.len(),
        };
        self.run(symbol, &[stretch], &[turned(symbol)])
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
