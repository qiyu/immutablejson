use pyo3::prelude::*;

mod freeze;
mod limits;
mod objects;
mod thaw;

#[pymodule]
fn _immutablejson(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(freeze::freeze, module)?)?;
    module.add_function(wrap_pyfunction!(thaw::thaw, module)?)?;
    Ok(())
}
