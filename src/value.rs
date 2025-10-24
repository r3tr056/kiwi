use std::collections::HashMap;

use serde_json::Value as JsonValue;

#[derive(Clone, Debug)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    List(Vec<Value>),
    Object(HashMap<String, Value>),
}

impl Value {
    pub fn from_json(value: JsonValue) -> Self {
        match value {
            JsonValue::Null => Value::Null,
            JsonValue::Bool(b) => Value::Bool(b),
            JsonValue::Number(n) => {
                if let Some(i) = n.as_i64() {
                    Value::Int(i)
                } else if let Some(f) = n.as_f64() {
                    Value::Float(f)
                } else {
                    Value::Null
                }
            }
            JsonValue::String(s) => Value::String(s),
            JsonValue::Array(items) => {
                Value::List(items.into_iter().map(Value::from_json).collect())
            }
            JsonValue::Object(map) => Value::Object(
                map.into_iter()
                    .map(|(k, v)| (k, Value::from_json(v)))
                    .collect(),
            ),
        }
    }

    pub fn to_json(&self) -> JsonValue {
        match self {
            Value::Null => JsonValue::Null,
            Value::Bool(b) => JsonValue::Bool(*b),
            Value::Int(i) => JsonValue::Number((*i).into()),
            Value::Float(f) => {
                serde_json::Number::from_f64(*f).map(JsonValue::Number).unwrap_or(JsonValue::Null)
            }
            Value::String(s) => JsonValue::String(s.clone()),
            Value::List(items) => JsonValue::Array(items.iter().map(|v| v.to_json()).collect()),
            Value::Object(map) => JsonValue::Object(
                map.iter().map(|(k, v)| (k.clone(), v.to_json())).collect(),
            ),
        }
    }

    pub fn truthy(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Int(i) => *i != 0,
            Value::Float(f) => *f != 0.0,
            Value::String(s) => !s.is_empty(),
            Value::List(items) => !items.is_empty(),
            Value::Object(map) => !map.is_empty(),
        }
    }

    pub fn render(&self) -> String {
        match self {
            Value::Null => String::new(),
            Value::Bool(true) => "true".into(),
            Value::Bool(false) => "false".into(),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => {
                if f.fract() == 0.0 {
                    format!("{:.0}", f)
                } else {
                    f.to_string()
                }
            }
            Value::String(s) => s.clone(),
            Value::List(items) => {
                let parts: Vec<String> = items.iter().map(|v| v.render()).collect();
                format!("[{}]", parts.join(", "))
            }
            Value::Object(map) => {
                let parts: Vec<String> = map
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k, v.render()))
                    .collect();
                format!("{{{}}}", parts.join(", "))
            }
        }
    }

    pub fn get_attr(&self, key: &str) -> Option<Value> {
        match self {
            Value::Object(map) => map.get(key).cloned(),
            Value::List(list) => key
                .parse::<isize>()
                .ok()
                .and_then(|idx| Self::get_index_from_list(list, idx)),
            Value::String(s) => key
                .parse::<isize>()
                .ok()
                .and_then(|idx| Self::get_char_from_string(s, idx)),
            _ => None,
        }
    }

    pub fn index(&self, index: &Value) -> Option<Value> {
        match (self, index) {
            (Value::List(list), Value::Int(i)) => Self::get_index_from_list(list, *i as isize),
            (Value::List(list), Value::Float(f)) => Self::get_index_from_list(list, *f as isize),
            (Value::Object(map), Value::String(key)) => map.get(key).cloned(),
            (Value::Object(map), Value::Int(i)) => map.get(&i.to_string()).cloned(),
            (Value::String(s), Value::Int(i)) => Self::get_char_from_string(s, *i as isize),
            (Value::String(s), Value::Float(f)) => Self::get_char_from_string(s, *f as isize),
            _ => None,
        }
    }

    pub fn len(&self) -> Option<usize> {
        match self {
            Value::String(s) => Some(s.chars().count()),
            Value::List(items) => Some(items.len()),
            Value::Object(map) => Some(map.len()),
            _ => None,
        }
    }

    fn get_index_from_list(list: &Vec<Value>, idx: isize) -> Option<Value> {
        if list.is_empty() {
            return None;
        }
        let len = list.len() as isize;
        let normalized = if idx < 0 { len + idx } else { idx };
        if normalized < 0 || normalized >= len {
            None
        } else {
            list.get(normalized as usize).cloned()
        }
    }

    fn get_char_from_string(s: &str, idx: isize) -> Option<Value> {
        let chars: Vec<char> = s.chars().collect();
        if chars.is_empty() {
            return None;
        }
        let len = chars.len() as isize;
        let normalized = if idx < 0 { len + idx } else { idx };
        if normalized < 0 || normalized >= len {
            None
        } else {
            chars
                .get(normalized as usize)
                .map(|c| Value::String(c.to_string()))
        }
    }
}
