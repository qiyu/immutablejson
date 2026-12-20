use pyo3::IntoPyObjectExt;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyString, PyTuple};
use serde_core::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use std::{cell::RefCell, fmt};

mod freeze;
mod objects;
mod tape;
mod thaw;

struct Builder<'py, 'de> {
    py: Python<'py>,
    shapes: RefCell<objects::Shapes>,
    error: RefCell<Option<PyErr>>,
    strings: RefCell<[Option<(&'de str, Py<PyString>)>; 256]>,
}

impl Builder<'_, '_> {
    fn convert<T, E: de::Error>(&self, result: PyResult<T>) -> Result<T, E> {
        result.map_err(|err| {
            self.error.replace(Some(err));
            E::custom("Python object construction failed")
        })
    }
}

impl<'de> DeserializeSeed<'de> for &Builder<'_, 'de> {
    type Value = Py<PyAny>;

    fn deserialize<D: de::Deserializer<'de>>(self, de: D) -> Result<Self::Value, D::Error> {
        de.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for &Builder<'_, 'de> {
    type Value = Py<PyAny>;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a JSON value")
    }
    fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(self.py.None())
    }
    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Self::Value, E> {
        self.convert(v.into_py_any(self.py))
    }
    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Self::Value, E> {
        self.convert(v.into_py_any(self.py))
    }
    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Self::Value, E> {
        self.convert(v.into_py_any(self.py))
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Self::Value, E> {
        self.convert(v.into_py_any(self.py))
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
        self.convert(v.into_py_any(self.py))
    }

    fn visit_borrowed_str<E: de::Error>(self, v: &'de str) -> Result<Self::Value, E> {
        // Cache common keys and short labels for the lifetime of this input.
        if v.len() > 32 {
            return self.visit_str(v);
        }
        let slot = v
            .bytes()
            .fold(0u8, |h, b| h.wrapping_mul(31).wrapping_add(b)) as usize;
        let mut cache = self.strings.borrow_mut();
        if let Some((cached, key)) = &cache[slot] {
            if *cached == v {
                return Ok(key.clone_ref(self.py).into_any());
            }
        }
        let key = PyString::new(self.py, v).unbind();
        cache[slot] = Some((v, key.clone_ref(self.py)));
        Ok(key.into_any())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element_seed(self)? {
            items.push(item);
        }
        Ok(self
            .convert(PyTuple::new(self.py, items))?
            .into_any()
            .unbind())
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut entries = Vec::new();
        while let Some(key) = map.next_key_seed(self)? {
            entries.push((key, map.next_value_seed(self)?));
        }
        self.convert(self.shapes.borrow_mut().freeze(self.py, entries))
    }
}

/// Parse JSON text or UTF-8 bytes, converting arrays to tuples and objects to
/// built-in frozendict instances recursively.
#[pyfunction]
#[pyo3(signature = (data, /))]
fn loads(py: Python<'_>, data: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let json = if let Ok(text) = data.cast::<PyString>() {
        text.to_str()
            .map_err(|_| PyTypeError::new_err("loads() argument must be str or bytes"))?
    } else if let Ok(bytes) = data.cast::<PyBytes>() {
        std::str::from_utf8(bytes.as_bytes())
            .map_err(|error| PyValueError::new_err(format!("input is not valid UTF-8: {error}")))?
    } else {
        return Err(PyTypeError::new_err(
            "loads() argument must be str or bytes",
        ));
    };

    if let Some(result) = tape::parse(py, json) {
        return result;
    }
    let builder = Builder {
        py,
        shapes: RefCell::default(),
        error: RefCell::default(),
        strings: RefCell::new(std::array::from_fn(|_| None)),
    };
    let mut parser = serde_json::Deserializer::from_str(json);
    let result = (&builder).deserialize(&mut parser).and_then(|value| {
        parser.end()?;
        Ok(value)
    });
    result.map_err(|err| {
        builder
            .error
            .into_inner()
            .unwrap_or_else(|| PyValueError::new_err(format!("invalid JSON: {err}")))
    })
}

#[pymodule]
fn _immutablejson(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(freeze::freeze, module)?)?;
    module.add_function(wrap_pyfunction!(loads, module)?)?;
    module.add_function(wrap_pyfunction!(thaw::thaw, module)?)?;
    Ok(())
}
