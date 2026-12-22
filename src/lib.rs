use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyString};

mod freeze;
mod limits;
mod objects;
mod tape;
mod thaw;

/// Parse JSON text or UTF-8 bytes, converting arrays to tuples and objects to
/// built-in frozendict instances recursively.
#[pyfunction]
#[pyo3(signature = (data, /))]
fn loads(py: Python<'_>, data: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let json = if let Ok(text) = data.cast::<PyString>() {
        text.to_str()?
    } else if let Ok(bytes) = data.cast::<PyBytes>() {
        std::str::from_utf8(bytes.as_bytes())
            .map_err(|error| PyValueError::new_err(format!("input is not valid UTF-8: {error}")))?
    } else {
        return Err(PyTypeError::new_err(
            "loads() argument must be str or bytes",
        ));
    };

    tape::parse(py, json)
}

#[pymodule]
fn _immutablejson(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(freeze::freeze, module)?)?;
    module.add_function(wrap_pyfunction!(loads, module)?)?;
    module.add_function(wrap_pyfunction!(thaw::thaw, module)?)?;
    Ok(())
}
