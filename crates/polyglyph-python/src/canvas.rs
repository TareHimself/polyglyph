use std::num::NonZeroUsize;

use numpy::prelude::*;
use numpy::{PyArray2, PyArray3, PyUntypedArray};
use polyglyph::Pixels;
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;

use crate::arrays::{borrow_for_writing, check_bytes, check_writeable};
use crate::values::{WholeNumber, refused};

/// The threads that drawing may use. Several canvases can share one pool at the same time.
#[pyclass(frozen, module = "polyglyph")]
pub struct ThreadPool {
    inner: polyglyph::ThreadPool,
}

/// Two arrays of the same height and width that text is drawn into.
///
/// To put the text on a page, blend once: `page * (1 - share) + text * share`, where
/// `share` is `mask / 255`.
#[pyclass(frozen, module = "polyglyph")]
pub struct Canvas {
    text: Py<PyUntypedArray>,
    mask: Py<PyUntypedArray>,
    pool: Option<Py<ThreadPool>>,
}

/// Arrays that passed every check.
struct Views<'py> {
    width: u32,
    height: u32,
    pixels: Pixels,
    text: Bound<'py, PyArray3<u8>>,
    mask: Bound<'py, PyArray2<u8>>,
}

#[pymethods]
impl ThreadPool {
    /// Starts the threads. They stop when the pool is no longer used.
    #[new]
    fn new(threads: WholeNumber) -> PyResult<Self> {
        let allowed = "a number of threads, 1 or more";
        let threads: usize = threads.within(allowed)?;
        let threads = NonZeroUsize::new(threads)
            .ok_or_else(|| refused(format!("{threads} is not {allowed}")))?;
        let inner = polyglyph::ThreadPool::new(threads)
            .map_err(|error| PyRuntimeError::new_err(error.to_string()))?;
        Ok(Self { inner })
    }
}

#[pymethods]
impl Canvas {
    /// Drawing adds to what the arrays hold, so start with zeros.
    ///
    /// `text` has the shape (height, width, 3) or (height, width, 4), and `mask` (height, width).
    /// Both hold uint8. Without a `pool`, no thread is started.
    #[new]
    #[pyo3(signature = (text, mask, *, pool=None))]
    fn new(
        text: &Bound<'_, PyUntypedArray>,
        mask: &Bound<'_, PyUntypedArray>,
        pool: Option<Py<ThreadPool>>,
    ) -> PyResult<Self> {
        Views::new(text, mask)?;
        Ok(Self {
            text: text.clone().unbind(),
            mask: mask.clone().unbind(),
            pool,
        })
    }
}

impl Canvas {
    pub fn draw(
        &self,
        py: Python<'_>,
        areas: &[polyglyph::TextArea<'_>],
    ) -> PyResult<Vec<Result<polyglyph::Layout, polyglyph::DrawError>>> {
        let views = Views::new(self.text.bind(py), self.mask.bind(py))?;
        let mut text = borrow_for_writing(&views.text)?;
        let mut mask = borrow_for_writing(&views.mask)?;
        let pool = self.pool.as_ref().map(|pool| &pool.get().inner);
        let mut canvas = polyglyph::Canvas::new(
            views.width,
            views.height,
            views.pixels,
            text.as_slice_mut()?,
            mask.as_slice_mut()?,
            pool,
        )
        .map_err(refused)?;
        Ok(py.detach(|| polyglyph::draw(&mut canvas, areas)))
    }
}

impl<'py> Views<'py> {
    fn new(text: &Bound<'py, PyUntypedArray>, mask: &Bound<'py, PyUntypedArray>) -> PyResult<Self> {
        let (height, width, pixels) = match *text.shape() {
            [height, width, 3] => (height, width, Pixels::Rgb),
            [height, width, 4] => (height, width, Pixels::Rgba),
            _ => {
                let shape = text.getattr("shape")?;
                return Err(refused(format!(
                    "text has to have the shape (height, width, 3) or (height, width, 4), \
                     not {shape}"
                )));
            }
        };
        if mask.shape() != [height, width] {
            let shape = mask.getattr("shape")?;
            return Err(refused(format!(
                "mask has to have the height and width of text, ({height}, {width}), not {shape}"
            )));
        }
        for (array, name) in [(text, "text"), (mask, "mask")] {
            check_bytes(array, name)?;
            check_writeable(array, name)?;
        }
        check_separate(text, mask)?;
        Ok(Self {
            width: side(width)?,
            height: side(height)?,
            pixels,
            text: text.cast::<PyArray3<u8>>()?.clone(),
            mask: mask.cast::<PyArray2<u8>>()?.clone(),
        })
    }
}

fn check_separate(
    text: &Bound<'_, PyUntypedArray>,
    mask: &Bound<'_, PyUntypedArray>,
) -> PyResult<()> {
    let numpy = text.py().import("numpy")?;
    if numpy
        .call_method1("may_share_memory", (text, mask))?
        .extract()?
    {
        Err(refused(
            "text and mask have to be separate arrays, but they share memory",
        ))
    } else {
        Ok(())
    }
}

fn side(pixels: usize) -> PyResult<u32> {
    u32::try_from(pixels).map_err(|_| {
        refused(format!(
            "a side of {pixels} pixels is too long, the most is {}",
            u32::MAX
        ))
    })
}
