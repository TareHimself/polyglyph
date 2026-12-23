use tiny_skia::{FillRule, Mask, Path, Rect, Transform};

use super::DrawError;
use super::band::band_around;
use super::canvas::CanvasSize;
use super::glyphs::Placement;
use crate::fit::Layout;
use crate::shape::FontPack;

/// In pixels. Edges snap to a quarter of a pixel, so a smaller overhang covers nothing.
const INVISIBLE_OVERHANG: f32 = 0.1;

/// The coverage of one text, only as large as the text and its outline.
#[derive(Default)]
pub(crate) struct Drawing {
    left: usize,
    top: usize,
    width: usize,
    letters: Vec<u8>,
    around: Vec<u8>,
}

pub(super) struct Row<'a> {
    pub(super) x: usize,
    pub(super) y: usize,
    pub(super) letters: &'a [u8],
    pub(super) around: &'a [u8],
}

/// Whole pixels, from the origin that the glyphs were placed from.
#[derive(Clone, Copy)]
struct PixelBox {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl Drawing {
    /// `outline` is the width on each side of a letter, in pixels.
    pub(crate) fn new(
        layout: &Layout,
        font: &FontPack,
        outline: f32,
        canvas: CanvasSize,
    ) -> Result<Self, DrawError> {
        let origin = whole_pixel_near(layout);
        let placement = Placement {
            layout,
            font,
            origin,
        };
        let letters = placement.letters()?;
        let Some(ink) = PixelBox::around(letters.iter().filter_map(Path::compute_tight_bounds))
        else {
            return Ok(Self::default());
        };
        ink.place_on(canvas, origin)
            .ok_or(DrawError::OutsideCanvas)?;

        let bands: Vec<Path> = if outline > 0.0 {
            let bands = letters.iter().map(|letter| band_around(letter, outline));
            bands.flatten().collect()
        } else {
            Vec::new()
        };
        let pixels = PixelBox::around(bands.iter().map(Path::bounds))
            .map_or(ink, |around| around.union(ink));
        if !pixels.covers_a_pixel() {
            return Ok(Self::default());
        }
        let (left, top) = pixels
            .place_on(canvas, origin)
            .ok_or(DrawError::OutsideCanvas)?;
        Ok(Self {
            left,
            top,
            width: pixel_count(pixels.width()) as usize,
            letters: pixels.coverage_of(&letters),
            around: pixels.coverage_of(&bands),
        })
    }

    pub(super) fn rows(&self) -> impl Iterator<Item = Row<'_>> {
        let width = self.width.max(1);
        let rows = self.letters.chunks(width).zip(self.around.chunks(width));
        rows.zip(self.top..).map(|((letters, around), y)| Row {
            x: self.left,
            y,
            letters,
            around,
        })
    }
}

/// Curves near 0 keep their precision, wherever the text is on the canvas.
fn whole_pixel_near(layout: &Layout) -> (f32, f32) {
    let mut glyphs = layout.lines.iter().flat_map(|line| &line.glyphs);
    glyphs
        .next()
        .map_or((0.0, 0.0), |glyph| (glyph.x.floor(), glyph.y.floor()))
}

impl PixelBox {
    fn around(bounds: impl Iterator<Item = Rect>) -> Option<Self> {
        bounds.map(Self::covered_by).reduce(Self::union)
    }

    fn covers_a_pixel(self) -> bool {
        self.width() > 0.0 && self.height() > 0.0
    }

    fn covered_by(bounds: Rect) -> Self {
        Self {
            left: (bounds.left() + INVISIBLE_OVERHANG).floor(),
            top: (bounds.top() + INVISIBLE_OVERHANG).floor(),
            right: (bounds.right() - INVISIBLE_OVERHANG).ceil(),
            bottom: (bounds.bottom() - INVISIBLE_OVERHANG).ceil(),
        }
    }

    fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    fn width(self) -> f32 {
        self.right - self.left
    }

    fn height(self) -> f32 {
        self.bottom - self.top
    }

    /// The left and top pixel on the canvas, or `None` when part of the box is outside.
    fn place_on(self, canvas: CanvasSize, origin: (f32, f32)) -> Option<(usize, usize)> {
        let left = place_side(self.left, self.right, origin.0, canvas.width)?;
        let top = place_side(self.top, self.bottom, origin.1, canvas.height)?;
        Some((left, top))
    }

    fn coverage_of(self, paths: &[Path]) -> Vec<u8> {
        let (width, height) = (pixel_count(self.width()), pixel_count(self.height()));
        let mut mask = Mask::new(width, height).expect("the box covers at least one pixel");
        let to_box = Transform::from_translate(-self.left, -self.top);
        for path in paths {
            mask.fill_path(path, FillRule::Winding, true, to_box);
        }
        mask.take()
    }
}

fn place_side(start: f32, end: f32, origin: f32, length: u32) -> Option<usize> {
    let start = f64::from(origin) + f64::from(start);
    let end = f64::from(origin) + f64::from(end);
    (start >= 0.0 && end <= f64::from(length)).then(|| pixel_count(start) as usize)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "only whole numbers from 0 to the side of a canvas get here"
)]
fn pixel_count(whole: impl Into<f64>) -> u32 {
    whole.into() as u32
}
