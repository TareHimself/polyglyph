use pyo3::prelude::*;

use crate::values::{WholeNumber, refused};

/// A font that text can be measured and drawn with.
#[pyclass(frozen, module = "polyglyph")]
pub struct Font {
    inner: polyglyph::Font,
    alone: polyglyph::FontPack,
}

/// A main font, and fallback fonts for the letters that it cannot show.
#[pyclass(frozen, module = "polyglyph")]
pub struct FontPack {
    inner: polyglyph::FontPack,
}

/// What a text can be drawn with.
#[derive(FromPyObject, IntoPyObject, IntoPyObjectRef)]
pub enum Fonts {
    #[pyo3(annotation = "Font")]
    One(Py<Font>),
    #[pyo3(annotation = "FontPack")]
    Pack(Py<FontPack>),
}

#[pymethods]
impl Font {
    /// `index` picks a font inside a collection file.
    #[staticmethod]
    #[pyo3(signature = (data, index=WholeNumber::Fits(0)), text_signature = "(data, index=0)")]
    fn from_bytes(data: &[u8], index: WholeNumber) -> PyResult<Self> {
        let index = index.within("the position of a font in a file, 0 or more")?;
        let inner = polyglyph::Font::from_bytes(data, index).map_err(refused)?;
        let alone = inner.clone().into();
        Ok(Self { inner, alone })
    }
}

#[pymethods]
impl FontPack {
    /// The fallbacks are tried in order. A word stays in one font when any font has all its letters.
    #[new]
    fn new(main: &Bound<'_, Font>, fallbacks: &Bound<'_, PyAny>) -> PyResult<Self> {
        let fallbacks: Vec<polyglyph::Font> = fallbacks
            .try_iter()?
            .map(|font| Ok(font?.cast_into::<Font>()?.get().inner.clone()))
            .collect::<PyResult<_>>()?;
        let inner = polyglyph::FontPack::new(main.get().inner.clone(), fallbacks);
        Ok(Self { inner })
    }
}

impl Fonts {
    pub fn as_rust(&self) -> &polyglyph::FontPack {
        match self {
            Self::One(font) => &font.get().alone,
            Self::Pack(pack) => &pack.get().inner,
        }
    }
}
