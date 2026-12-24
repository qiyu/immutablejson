// Layout of yyjson_val from the pinned yyjson.h. Container offsets count bytes.
use crate::{limits::MAX_DEPTH, objects::Shapes};
use pyo3::ffi;
use pyo3::{
    IntoPyObjectExt,
    exceptions::{PyMemoryError, PyValueError},
    prelude::*,
    types::{PyInt, PyString},
};
use std::ffi::{CStr, c_char};
#[repr(C)]
struct Node {
    tag: u64,
    payload: Payload,
}
#[repr(C)]
union Payload {
    string: *const u8,
    _alignment: u64,
}
#[repr(C)]
#[derive(Default)]
struct ReadError {
    code: u32,
    msg: *const c_char,
    pos: usize,
}

unsafe extern "C" {
    fn ij_out_of_memory(err: *const ReadError) -> bool;
    fn ij_parse(s: *const u8, n: usize, err: *mut ReadError) -> *mut std::ffi::c_void;
    fn ij_root(doc: *mut std::ffi::c_void) -> *const Node;
    fn ij_free(doc: *mut std::ffi::c_void);
}
struct Doc(*mut std::ffi::c_void);
impl Drop for Doc {
    fn drop(&mut self) {
        unsafe { ij_free(self.0) }
    }
}

struct Builder<'py, 'doc> {
    py: Python<'py>,
    shapes: Shapes,
    strings: [Option<(&'doc str, Py<PyString>)>; 256],
}

impl<'doc> Builder<'_, 'doc> {
    fn string(&mut self, text: &'doc str) -> PyResult<Py<PyAny>> {
        if text.len() > 32 {
            return text.into_py_any(self.py);
        }
        let slot = text
            .bytes()
            .fold(0u8, |h, b| h.wrapping_mul(31).wrapping_add(b)) as usize;
        if let Some((cached, key)) = &self.strings[slot] {
            if *cached == text {
                return Ok(key.clone_ref(self.py).into_any());
            }
        }
        let key = PyString::new(self.py, text).unbind();
        self.strings[slot] = Some((text, key.clone_ref(self.py)));
        Ok(key.into_any())
    }
}

// yyjson has already checked the JSON number grammar.
fn number(py: Python<'_>, token: &str) -> PyResult<Py<PyAny>> {
    if token.contains(['.', 'e', 'E']) {
        let n = token
            .parse::<f64>()
            .map_err(|_| PyValueError::new_err("invalid JSON: invalid number"))?;
        if !n.is_finite() {
            return Err(PyValueError::new_err("invalid JSON: number out of range"));
        }
        return n.into_py_any(py);
    }
    if token.starts_with('-') {
        if let Ok(n) = token.parse::<i64>() {
            return n.into_py_any(py);
        }
    } else if let Ok(n) = token.parse::<u64>() {
        return n.into_py_any(py);
    }
    // Python's int constructor honors the interpreter's decimal digit limit.
    Ok(py.get_type::<PyInt>().call1((token,))?.unbind())
}

pub(super) fn parse(py: Python<'_>, text: &str) -> PyResult<Py<PyAny>> {
    let mut err = ReadError::default();
    let p = unsafe { ij_parse(text.as_ptr(), text.len(), &mut err) };
    if p.is_null() {
        if unsafe { ij_out_of_memory(&err) } {
            return Err(PyMemoryError::new_err("yyjson allocation failed"));
        }
        // yyjson error messages are static null-terminated strings.
        let message = if err.msg.is_null() {
            "parse failed".into()
        } else {
            unsafe { CStr::from_ptr(err.msg) }.to_string_lossy()
        };
        return Err(PyValueError::new_err(format!(
            "invalid JSON: {message} at byte {}",
            err.pos
        )));
    }
    let doc = Doc(p);
    let mut b = Builder {
        py,
        shapes: Shapes::default(),
        strings: std::array::from_fn(|_| None),
    };
    unsafe { read(&mut b, ij_root(doc.0), 0) }.map(|(value, _)| value)
}

// Every cursor comes from this live document. Children immediately follow each
// container, and recursively reading one value advances past its entire subtree.
unsafe fn read<'a>(
    b: &mut Builder<'_, 'a>,
    cursor: *const Node,
    depth: usize,
) -> PyResult<(Py<PyAny>, *const Node)> {
    let node = unsafe { &*cursor };
    let kind = node.tag as u8;
    let len = (node.tag >> 8) as usize;
    let mut next = unsafe { cursor.add(1) };
    let py = b.py;
    let obj = match kind & 7 {
        1 => {
            let bytes = unsafe { std::slice::from_raw_parts(node.payload.string, len) };
            let token = unsafe { std::str::from_utf8_unchecked(bytes) };
            number(py, token)?
        }
        2 => py.None(),
        3 => (kind == 11).into_py_any(py)?,
        5 => {
            let bytes = unsafe { std::slice::from_raw_parts(node.payload.string, len) };
            let s = unsafe { std::str::from_utf8_unchecked(bytes) };
            b.string(s)?
        }
        6 | 7 if depth >= MAX_DEPTH => {
            return Err(PyValueError::new_err(
                "invalid JSON: recursion limit exceeded",
            ));
        }
        6 => {
            let tuple =
                unsafe { Bound::from_owned_ptr_or_err(py, ffi::PyTuple_New(len as isize)) }?;
            // Recursive conversions can allocate and run the Python GC. Keep a
            // partially initialized tuple private until every slot is valid.
            if len > 0 {
                unsafe { ffi::PyObject_GC_UnTrack(tuple.as_ptr().cast()) }
            }
            for i in 0..len {
                let (item, end) = unsafe { read(b, next, depth + 1) }?;
                next = end;
                // Fresh tuple with exactly len slots. SET_ITEM steals the new reference.
                unsafe { ffi::PyTuple_SET_ITEM(tuple.as_ptr(), i as isize, item.into_ptr()) }
            }
            if len > 0 {
                unsafe { ffi::PyObject_GC_Track(tuple.as_ptr().cast()) }
            }
            tuple.unbind()
        }
        7 => {
            let mut entries = Vec::with_capacity(len);
            for _ in 0..len {
                let (k, v) = unsafe { read(b, next, depth + 1) }?;
                let (item, end) = unsafe { read(b, v, depth + 1) }?;
                next = end;
                entries.push((k, item));
            }
            b.shapes.freeze(py, entries)?
        }
        _ => return Err(PyValueError::new_err("invalid JSON: unexpected node")),
    };
    Ok((obj, next))
}
