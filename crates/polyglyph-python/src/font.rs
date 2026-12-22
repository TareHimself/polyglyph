use pyo3::prelude::*;

use crate::values::{WholeNumber, refused};

/// A font that text can be measured and drawn with.
#[pyclass(frozen, module = "polyglyph")]
pub struct Font {
    pub inner: polyglyph::Font,
}

#[pymethods]
impl Font {
    /// `index` picks a font inside a collection file.
    #[staticmethod]
    #[pyo3(signature = (data, index=WholeNumber::Fits(0)), text_signature = "(data, index=0)")]
    fn from_bytes(data: &[u8], index: WholeNumber) -> PyResult<Self> {
        let index = index.within("the position of a font in a file, 0 or more")?;
        let inner = polyglyph::Font::from_bytes(data, index).map_err(refused)?;
        Ok(Self { inner })
    }
}
