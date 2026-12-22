use std::error::Error;
use std::fmt;

use super::blend::blend;
use super::drawing::Drawing;
use super::pool::ThreadPool;

/// The format of the text view, one byte per channel. BGR works too, with the colors in that order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pixels {
    Rgb,
    /// The alpha channel holds the same numbers as the mask.
    Rgba,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colors {
    pub text: [u8; 3],
    pub outline: [u8; 3],
}

/// Two views of the same size that text is drawn into.
///
/// The text view gets the colors at full strength. The mask gets one byte per pixel: how much of it
/// the text and its outline cover. To put the text on a page, blend once:
/// `page * (1 - mask) + text * mask`.
#[derive(Debug)]
pub struct Canvas<'a> {
    size: CanvasSize,
    pixels: Pixels,
    text: &'a mut [u8],
    mask: &'a mut [u8],
    pool: Option<&'a ThreadPool>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct CanvasSize {
    pub(super) width: u32,
    pub(super) height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasError {
    /// The number of bytes in the text view or the mask.
    WrongLength { expected: usize, actual: usize },
}

impl<'a> Canvas<'a> {
    /// Drawing adds to what the views hold, so start with zeros.
    ///
    /// `text` has 3 or 4 bytes per pixel and `mask` has one, row by row without gaps. With a `pool`,
    /// texts are fitted and drawn on its threads. Without one, no thread is started.
    ///
    /// # Errors
    ///
    /// When a view does not have the length that `width`, `height` and `pixels` ask for.
    pub fn new(
        width: u32,
        height: u32,
        pixels: Pixels,
        text: &'a mut [u8],
        mask: &'a mut [u8],
        pool: Option<&'a ThreadPool>,
    ) -> Result<Self, CanvasError> {
        let area = (width as usize).saturating_mul(height as usize);
        check_length(text, area.saturating_mul(pixels.channels()))?;
        check_length(mask, area)?;
        Ok(Self {
            size: CanvasSize { width, height },
            pixels,
            text,
            mask,
            pool,
        })
    }

    pub(crate) fn size(&self) -> CanvasSize {
        self.size
    }

    pub(crate) fn map_on_pool<T: Sync, R: Send>(
        &self,
        items: &[T],
        job: impl Fn(&T) -> R + Sync + Send,
    ) -> Vec<R> {
        match self.pool {
            Some(pool) => pool.map(items, job),
            None => items.iter().map(job).collect(),
        }
    }

    pub(crate) fn put(&mut self, drawing: &Drawing, colors: Colors) {
        let channels = self.pixels.channels();
        for row in drawing.rows() {
            let start = row.y * self.size.width as usize + row.x;
            let text = &mut self.text[start * channels..][..row.letters.len() * channels];
            let mask = &mut self.mask[start..][..row.letters.len()];
            let coverage = row.letters.iter().zip(row.around);
            let pixels = text.chunks_exact_mut(channels).zip(mask);
            for ((pixel, covered), (&letter, &around)) in pixels.zip(coverage) {
                blend(pixel, covered, letter, around, colors);
            }
        }
    }
}

impl Pixels {
    fn channels(self) -> usize {
        match self {
            Self::Rgb => 3,
            Self::Rgba => 4,
        }
    }
}

fn check_length(view: &[u8], expected: usize) -> Result<(), CanvasError> {
    if view.len() == expected {
        Ok(())
    } else {
        Err(CanvasError::WrongLength {
            expected,
            actual: view.len(),
        })
    }
}

impl fmt::Display for CanvasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongLength { expected, actual } => {
                write!(f, "a view needs {expected} bytes but has {actual}")
            }
        }
    }
}

impl Error for CanvasError {}
