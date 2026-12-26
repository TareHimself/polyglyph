mod arrays;
mod canvas;
mod draw;
mod errors;
mod font;
mod layout;
mod options;
mod region;
mod values;

use pyo3::prelude::*;

#[pymodule]
#[pyo3(name = "polyglyph")]
mod python_module {
    use pyo3::prelude::*;

    #[pymodule_export]
    use crate::canvas::{Canvas, ThreadPool};
    #[pymodule_export]
    use crate::draw::{Colors, DrawResults, TextArea, draw};
    #[pymodule_export]
    use crate::errors::{DrawError, FitError, TextsNotDrawn};
    #[pymodule_export]
    use crate::font::{Font, FontPack};
    #[pymodule_export]
    use crate::layout::{Glyph, Layout, Line, fit};
    #[pymodule_export]
    use crate::options::{FitOptions, supports_hyphenation};
    #[pymodule_export]
    use crate::region::Region;

    #[pymodule_init]
    fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
        module.add("__version__", env!("CARGO_PKG_VERSION"))
    }
}
