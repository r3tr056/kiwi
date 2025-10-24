#[cfg(feature = "python")]
use pyo3::prelude::*;
#[cfg(feature = "python")]
use pyo3::types::{PyDict, PyList};
#[cfg(feature = "python")]
use std::collections::HashMap;

#[cfg(feature = "python")]
use crate::runtime::{Context, Engine};
#[cfg(feature = "python")]
use crate::templ_lexer::TemplLexerOptions;
#[cfg(feature = "python")]
use crate::value::Value;

#[cfg(feature = "python")]
#[pyclass]
pub struct Template {
    engine: Engine,
    template_name: String,
}

#[cfg(feature = "python")]
#[pymethods]
impl Template {
    #[new]
    fn new(source: &str) -> PyResult<Self> {
        let mut engine = Engine::new();
        let template_name = "__main__".to_string();
        engine
            .add_template(template_name.clone(), source)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        Ok(Self {
            engine,
            template_name,
        })
    }

    fn render(&self, py: Python, context: Option<&PyDict>) -> PyResult<String> {
        let mut ctx = if let Some(dict) = context {
            Context::from_map(py_dict_to_context(py, dict)?)
        } else {
            Context::new()
        };

        self.engine
            .render(&self.template_name, &mut ctx)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
    }
}

#[cfg(feature = "python")]
#[pyclass]
pub struct Environment {
    engine: Engine,
}

#[cfg(feature = "python")]
#[pymethods]
impl Environment {
    #[new]
    #[pyo3(signature = (
        trim_blocks=false,
        lstrip_blocks=false,
        keep_trailing_newline=false,
        line_statement_prefix=None,
        line_comment_prefix=None
    ))]
    fn new(
        trim_blocks: bool,
        lstrip_blocks: bool,
        keep_trailing_newline: bool,
        line_statement_prefix: Option<String>,
        line_comment_prefix: Option<String>,
    ) -> Self {
        let opts = TemplLexerOptions {
            trim_blocks,
            lstrip_blocks,
            keep_trailing_newline,
            line_statement_prefix,
            line_comment_prefix,
        };
        Self {
            engine: Engine::with_options(opts),
        }
    }

    fn add_template(&mut self, name: String, source: &str) -> PyResult<()> {
        self.engine
            .add_template(name, source)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))
    }

    fn get_template(&self, name: &str) -> PyResult<TemplateRef> {
        let _ = name; // Template reference simplified for now
        Ok(TemplateRef {})
    }

    fn from_string(&self, source: &str) -> PyResult<TemplateRef> {
        let _ = source; // Template reference simplified for now
        Ok(TemplateRef {})
    }

    fn render_template(
        &self,
        py: Python,
        name: &str,
        context: Option<&PyDict>,
    ) -> PyResult<String> {
        let mut ctx = if let Some(dict) = context {
            Context::from_map(py_dict_to_context(py, dict)?)
        } else {
            Context::new()
        };

        self.engine
            .render(name, &mut ctx)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
    }

    fn render_string(&self, py: Python, source: &str, context: Option<&PyDict>) -> PyResult<String> {
        let mut ctx = if let Some(dict) = context {
            Context::from_map(py_dict_to_context(py, dict)?)
        } else {
            Context::new()
        };

        self.engine
            .render_string(source, &mut ctx)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
    }
}

#[cfg(feature = "python")]
#[pyclass]
pub struct TemplateRef {
    // Reference to a template in an environment
    // Currently simplified - would need engine access for full implementation
}

#[cfg(feature = "python")]
#[pymethods]
impl TemplateRef {
    fn render(&self, py: Python, context: Option<&PyDict>) -> PyResult<String> {
        // This would need access to the engine - simplified for now
        let _ = (py, context);
        Err(PyErr::new::<pyo3::exceptions::PyNotImplementedError, _>(
            "Use Environment.render_template instead",
        ))
    }
}

#[cfg(feature = "python")]
fn py_dict_to_context(py: Python, dict: &PyDict) -> PyResult<HashMap<String, Value>> {
    let mut map = HashMap::new();
    for (key, value) in dict.iter() {
        let key_str: String = key.extract()?;
        let val = py_object_to_value(py, value)?;
        map.insert(key_str, val);
    }
    Ok(map)
}

#[cfg(feature = "python")]
fn py_object_to_value(py: Python, obj: &PyAny) -> PyResult<Value> {
    if obj.is_none() {
        Ok(Value::Null)
    } else if let Ok(b) = obj.extract::<bool>() {
        Ok(Value::Bool(b))
    } else if let Ok(i) = obj.extract::<i64>() {
        Ok(Value::Int(i))
    } else if let Ok(f) = obj.extract::<f64>() {
        Ok(Value::Float(f))
    } else if let Ok(s) = obj.extract::<String>() {
        Ok(Value::String(s))
    } else if let Ok(list) = obj.downcast::<PyList>() {
        let mut items = Vec::new();
        for item in list.iter() {
            items.push(py_object_to_value(py, item)?);
        }
        Ok(Value::List(items))
    } else if let Ok(dict) = obj.downcast::<PyDict>() {
        let mut map = HashMap::new();
        for (key, value) in dict.iter() {
            let key_str: String = key.extract()?;
            let val = py_object_to_value(py, value)?;
            map.insert(key_str, val);
        }
        Ok(Value::Object(map))
    } else {
        // Try to convert to string as fallback
        match obj.str() {
            Ok(s) => Ok(Value::String(s.to_string())),
            Err(_) => Ok(Value::Null),
        }
    }
}

#[cfg(feature = "python")]
#[pymodule]
fn kiwi(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<Template>()?;
    m.add_class::<Environment>()?;
    m.add_class::<TemplateRef>()?;
    Ok(())
}
