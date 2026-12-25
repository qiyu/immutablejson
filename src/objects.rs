use pyo3::{
    ffi,
    prelude::*,
    types::{PyFrozenDict, PyTuple},
};

#[derive(Default)]
pub struct Shapes([Option<Py<PyTuple>>; 32]);

impl Shapes {
    pub fn freeze(
        &mut self,
        py: Python<'_>,
        entries: Vec<(Py<PyAny>, Py<PyAny>)>,
    ) -> PyResult<Py<PyAny>> {
        if entries.is_empty() {
            return Ok(PyFrozenDict::empty(py)?.into_any().unbind());
        }
        // Wide objects bypass the small-schema cache.
        if entries.len() > 32 {
            return Ok(PyFrozenDict::new(py, entries)?.into_any().unbind());
        }
        let slot = (entries[0].0.bind(py).hash()? as usize ^ entries.len()) & 31;
        let cached = &mut self.0[slot];
        // Existing dictionaries have unique keys. Reuse only identical key objects.
        let matches = cached.as_ref().is_some_and(|shape| {
            let names = shape.bind(py).as_slice();
            names.len() == entries.len()
                && names
                    .iter()
                    .zip(&entries)
                    .all(|(name, (key, _))| name.is(key.bind(py)))
        });
        if !matches {
            *cached = Some(PyTuple::new(py, entries.iter().map(|(key, _)| key.bind(py)))?.unbind());
        }
        let shape = cached.as_ref().expect("validated keyword names");
        let mut args = [std::ptr::null_mut(); 32];
        for (slot, (_, value)) in args.iter_mut().zip(&entries) {
            *slot = value.as_ptr();
        }
        // All keyword names are unique strings. shape owns them and entries owns
        // every borrowed value until vectorcall returns a new reference or NULL.
        let value = unsafe {
            Bound::from_owned_ptr_or_err(
                py,
                ffi::PyObject_Vectorcall(
                    py.get_type::<PyFrozenDict>().as_ptr(),
                    args.as_ptr(),
                    0,
                    shape.as_ptr(),
                ),
            )
        }?;
        Ok(value.unbind())
    }
}
