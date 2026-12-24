use crate::limits::MAX_DEPTH;
use crate::objects::Shapes;
use pyo3::exceptions::{PyRecursionError, PyTypeError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyFrozenDict, PyInt, PyList, PyString, PyTuple};

/// Freeze a tree of built-in JSON values, reusing keys and scalar objects.
#[pyfunction(signature = (value, /))]
pub fn freeze(value: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    freeze_value(value, &mut Shapes::default(), 0)
}

#[inline]
fn is_scalar(value: &Bound<'_, PyAny>) -> bool {
    value.is_none()
        || value.is_exact_instance_of::<PyInt>()
        || value.is_exact_instance_of::<PyString>()
        || value.is_exact_instance_of::<PyBool>()
        || value.is_exact_instance_of::<PyFloat>()
}

fn freeze_value(
    value: &Bound<'_, PyAny>,
    shapes: &mut Shapes,
    depth: usize,
) -> PyResult<Py<PyAny>> {
    let py = value.py();
    if is_scalar(value) {
        return Ok(value.clone().unbind());
    }
    if depth >= MAX_DEPTH {
        return Err(PyRecursionError::new_err(
            "freeze() exceeded 128 nested containers",
        ));
    }
    if let Ok(list) = value.cast_exact::<PyList>() {
        // Snapshot references before recursive allocation can run GC or Python callbacks.
        return freeze_sequence(&list.to_tuple(), shapes, depth);
    }
    if let Ok(tuple) = value.cast_exact::<PyTuple>() {
        return freeze_sequence(tuple, shapes, depth);
    }
    if let Ok(dict) = value.cast_exact::<PyFrozenDict>() {
        let entries = dict
            .iter()
            .map(|(key, child)| (key.unbind(), child.unbind()))
            .collect();
        return freeze_entries(py, entries, shapes, depth, Some(value));
    }
    if let Ok(dict) = value.cast_exact::<PyDict>() {
        // Capture owned references before recursive allocations can run Python GC.
        let entries: Vec<_> = pyo3::sync::critical_section::with_critical_section(dict, || {
            dict.iter()
                .map(|(key, child)| (key.unbind(), child.unbind()))
                .collect()
        });
        return freeze_entries(py, entries, shapes, depth, None);
    }
    Err(PyTypeError::new_err(
        "freeze() expects built-in JSON values",
    ))
}

fn freeze_entries(
    py: Python<'_>,
    mut entries: Vec<(Py<PyAny>, Py<PyAny>)>,
    shapes: &mut Shapes,
    depth: usize,
    original: Option<&Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    let mut changed = original.is_none();
    for (key, child) in &mut entries {
        if !key.bind(py).is_exact_instance_of::<PyString>() {
            return Err(PyTypeError::new_err(
                "freeze() requires str dictionary keys",
            ));
        }
        if !is_scalar(child.bind(py)) {
            let frozen = freeze_value(child.bind(py), shapes, depth + 1)?;
            changed |= !frozen.bind(py).is(child.bind(py));
            *child = frozen;
        }
    }
    if !changed {
        return Ok(original
            .expect("unchanged entries have an original")
            .clone()
            .unbind());
    }
    shapes.freeze_existing(py, entries)
}

fn freeze_sequence(
    tuple: &Bound<'_, PyTuple>,
    shapes: &mut Shapes,
    depth: usize,
) -> PyResult<Py<PyAny>> {
    // Allocate a replacement only after the first changed child.
    let mut replacement = None;
    for (index, item) in tuple.iter().enumerate() {
        let frozen = freeze_value(&item, shapes, depth + 1)?;
        if replacement.is_none() && !item.is(frozen.bind(tuple.py())) {
            let mut items = Vec::with_capacity(tuple.len());
            items.extend(tuple.iter().take(index).map(Bound::unbind));
            replacement = Some(items);
        }
        if let Some(items) = &mut replacement {
            items.push(frozen);
        }
    }
    match replacement {
        Some(items) => Ok(PyTuple::new(tuple.py(), items)?.into_any().unbind()),
        None => Ok(tuple.clone().into_any().unbind()),
    }
}
