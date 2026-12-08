// Layout of yyjson_val from the pinned yyjson.h. Container offsets count bytes.
use super::*;
use pyo3::ffi;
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
unsafe extern "C" {
    fn ij_parse(s: *const u8, n: usize) -> *mut std::ffi::c_void;
    fn ij_root(doc: *mut std::ffi::c_void) -> *const Node;
    fn ij_free(doc: *mut std::ffi::c_void);
}
struct Doc(*mut std::ffi::c_void);
impl Drop for Doc {
    fn drop(&mut self) {
        unsafe { ij_free(self.0) }
    }
}

pub(super) fn parse(py: Python<'_>, text: &str) -> Option<PyResult<Py<PyAny>>> {
    let p = unsafe { ij_parse(text.as_ptr(), text.len()) };
    if p.is_null() {
        return None;
    }
    let doc = Doc(p);
    let b = Builder {
        py,
        shapes: Default::default(),
        strings: RefCell::new(std::array::from_fn(|_| None)),
        error: Default::default(),
    };
    Some(unsafe { read(&b, ij_root(doc.0), 0) }.map(|(value, _)| value))
}

// Every cursor comes from this live document. Children immediately follow each
// container, and recursively reading one value advances past its entire subtree.
unsafe fn read<'a>(
    b: &Builder<'_, 'a>,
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
            if let Ok(n) = token.parse::<u64>() {
                n.into_py_any(py)?
            } else {
                let n: serde_json::Number = serde_json::from_str(token)
                    .map_err(|e| PyValueError::new_err(format!("invalid JSON: {e}")))?;
                if let Some(n) = n.as_i64() {
                    n.into_py_any(py)?
                } else {
                    n.as_f64().expect("JSON number fits f64").into_py_any(py)?
                }
            }
        }
        2 => py.None(),
        3 => (kind == 11).into_py_any(py)?,
        5 => {
            let bytes = unsafe { std::slice::from_raw_parts(node.payload.string, len) };
            let s = unsafe { std::str::from_utf8_unchecked(bytes) };
            b.visit_borrowed_str::<serde_json::Error>(s)
                .map_err(|e| PyValueError::new_err(e.to_string()))?
        }
        6 | 7 if depth >= 127 => {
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
            b.shapes.borrow_mut().freeze(py, entries)?
        }
        _ => return Err(PyValueError::new_err("invalid JSON: unexpected node")),
    };
    Ok((obj, next))
}
