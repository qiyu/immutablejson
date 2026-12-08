use crate::objects::Shapes;
use pyo3::exceptions::{PyRecursionError, PyTypeError};
use pyo3::types::{PyBool, PyDict, PyFloat, PyFrozenDict, PyInt, PyList, PyString, PyTuple};
use pyo3::{ffi, prelude::*};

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
    if depth >= 128 {
        return Err(PyRecursionError::new_err(
            "freeze() exceeded 128 nested containers",
        ));
    }
    if let Ok(list) = value.cast_exact::<PyList>() {
        return freeze_sequence(list.as_ptr(), false, py, shapes, depth);
    }
    if let Ok(tuple) = value.cast_exact::<PyTuple>() {
        let len = unsafe { ffi::PyTuple_GET_SIZE(tuple.as_ptr()) };
        let scalar_only = (0..len).all(|index| {
            let item = unsafe { ffi::PyTuple_GET_ITEM(tuple.as_ptr(), index) };
            is_scalar(&unsafe { Bound::from_borrowed_ptr(py, item) })
        });
        if !scalar_only {
            return freeze_sequence(tuple.as_ptr(), true, py, shapes, depth);
        }
        return Ok(value.clone().unbind());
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
    sequence: *mut ffi::PyObject,
    is_tuple: bool,
    py: Python<'_>,
    shapes: &mut Shapes,
    depth: usize,
) -> PyResult<Py<PyAny>> {
    let len = unsafe {
        if is_tuple {
            ffi::PyTuple_GET_SIZE(sequence)
        } else {
            ffi::PyList_GET_SIZE(sequence)
        }
    };
    // Freeze children before allocating the tuple so an error cannot leave a
    // partially initialized tuple that Python would later try to deallocate.
    let mut frozen_items = Vec::with_capacity(len as usize);
    let mut changed = false;
    for index in 0..len {
        let item = unsafe {
            if is_tuple {
                ffi::PyTuple_GET_ITEM(sequence, index)
            } else {
                ffi::PyList_GET_ITEM(sequence, index)
            }
        };
        let item = unsafe { Bound::from_borrowed_ptr(py, item) };
        let frozen = freeze_value(&item, shapes, depth + 1)?;
        changed |= frozen.as_ptr() != item.as_ptr();
        frozen_items.push(frozen);
    }
    if is_tuple && !changed {
        return Ok(unsafe { Bound::from_borrowed_ptr(py, sequence) }.unbind());
    }

    let tuple = unsafe {
        Bound::from_owned_ptr_or_err(py, ffi::PyTuple_New(len))?.cast_into_unchecked::<PyTuple>()
    };
    if len > 0 {
        unsafe { ffi::PyObject_GC_UnTrack(tuple.as_ptr().cast()) }
    }
    for (index, frozen) in frozen_items.into_iter().enumerate() {
        unsafe { ffi::PyTuple_SET_ITEM(tuple.as_ptr(), index as isize, frozen.into_ptr()) }
    }
    if len > 0 {
        unsafe { ffi::PyObject_GC_Track(tuple.as_ptr().cast()) }
    }
    Ok(tuple.into_any().unbind())
}
