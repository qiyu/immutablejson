use crate::limits::MAX_DEPTH;
use pyo3::exceptions::PyRecursionError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyFrozenDict, PyList, PyTuple};

/// Recursively convert built-in tuples and frozendicts, leaving other objects untouched.
#[pyfunction(signature = (value, /))]
pub fn thaw(value: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    thaw_value(value, 0)
}

fn thaw_value(value: &Bound<'_, PyAny>, depth: usize) -> PyResult<Py<PyAny>> {
    let next_depth = || {
        if depth >= MAX_DEPTH {
            Err(PyRecursionError::new_err(
                "thaw() exceeded 128 nested containers",
            ))
        } else {
            Ok(depth + 1)
        }
    };

    if let Ok(tuple) = value.cast_exact::<PyTuple>() {
        let depth = next_depth()?;
        let result = PyList::empty(value.py());
        for item in tuple.iter() {
            result.append(thaw_value(&item, depth)?)?;
        }
        return Ok(result.into_any().unbind());
    }
    if let Ok(dict) = value.cast_exact::<PyFrozenDict>() {
        let depth = next_depth()?;
        let result = PyDict::new(value.py());
        for (key, item) in dict.iter() {
            result.set_item(key, thaw_value(&item, depth)?)?;
        }
        return Ok(result.into_any().unbind());
    }
    Ok(value.clone().unbind())
}
