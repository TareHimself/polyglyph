use pyo3::prelude::*;

#[pymodule]
#[pyo3(name = "polyglyph")]
fn python_module(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", env!("CARGO_PKG_VERSION"))
}
