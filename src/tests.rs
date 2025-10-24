use std::collections::HashMap;

use crate::runtime::RuntimeError;
use crate::value::Value;

pub fn apply_test(
    name: &str,
    args: &[Value],
    kwargs: &HashMap<String, Value>,
) -> Result<bool, RuntimeError> {
    if args.is_empty() {
        return Err(RuntimeError {
            msg: "Test requires at least one argument".into(),
        });
    }

    let value = &args[0];

    match name {
        "defined" => Ok(!matches!(value, Value::Null)),
        "undefined" | "none" => Ok(matches!(value, Value::Null)),
        "even" => test_even(value),
        "odd" => test_odd(value),
        "divisibleby" => test_divisibleby(value, args.get(1)),
        "iterable" => test_iterable(value),
        "sequence" => test_sequence(value),
        "number" => test_number(value),
        "string" => test_string(value),
        "mapping" => test_mapping(value),
        "boolean" => test_boolean(value),
        "true" => Ok(matches!(value, Value::Bool(true))),
        "false" => Ok(matches!(value, Value::Bool(false))),
        "eq" | "equalto" => test_eq(value, args.get(1)),
        "ne" => test_ne(value, args.get(1)),
        "lt" | "lessthan" => test_lt(value, args.get(1)),
        "le" => test_le(value, args.get(1)),
        "gt" | "greaterthan" => test_gt(value, args.get(1)),
        "ge" => test_ge(value, args.get(1)),
        "in" => test_in(value, args.get(1)),
        "lower" => test_lower(value),
        "upper" => test_upper(value),
        "sameas" => test_sameas(value, args.get(1)),
        _ => {
            let _ = kwargs;
            Err(RuntimeError {
                msg: format!("Unknown test: {}", name),
            })
        }
    }
}

fn test_even(value: &Value) -> Result<bool, RuntimeError> {
    match value {
        Value::Int(i) => Ok(i % 2 == 0),
        _ => Ok(false),
    }
}

fn test_odd(value: &Value) -> Result<bool, RuntimeError> {
    match value {
        Value::Int(i) => Ok(i % 2 != 0),
        _ => Ok(false),
    }
}

fn test_divisibleby(value: &Value, divisor: Option<&Value>) -> Result<bool, RuntimeError> {
    match (value, divisor) {
        (Value::Int(n), Some(Value::Int(d))) => {
            if *d == 0 {
                Ok(false)
            } else {
                Ok(n % d == 0)
            }
        }
        _ => Ok(false),
    }
}

fn test_iterable(value: &Value) -> Result<bool, RuntimeError> {
    Ok(matches!(
        value,
        Value::List(_) | Value::String(_) | Value::Object(_)
    ))
}

fn test_sequence(value: &Value) -> Result<bool, RuntimeError> {
    Ok(matches!(value, Value::List(_) | Value::String(_)))
}

fn test_number(value: &Value) -> Result<bool, RuntimeError> {
    Ok(matches!(value, Value::Int(_) | Value::Float(_)))
}

fn test_string(value: &Value) -> Result<bool, RuntimeError> {
    Ok(matches!(value, Value::String(_)))
}

fn test_mapping(value: &Value) -> Result<bool, RuntimeError> {
    Ok(matches!(value, Value::Object(_)))
}

fn test_boolean(value: &Value) -> Result<bool, RuntimeError> {
    Ok(matches!(value, Value::Bool(_)))
}

fn test_eq(value: &Value, other: Option<&Value>) -> Result<bool, RuntimeError> {
    match other {
        Some(other_val) => Ok(values_equal(value, other_val)),
        None => Ok(false),
    }
}

fn test_ne(value: &Value, other: Option<&Value>) -> Result<bool, RuntimeError> {
    match other {
        Some(other_val) => Ok(!values_equal(value, other_val)),
        None => Ok(true),
    }
}

fn test_lt(value: &Value, other: Option<&Value>) -> Result<bool, RuntimeError> {
    match (value, other) {
        (Value::Int(a), Some(Value::Int(b))) => Ok(a < b),
        (Value::Float(a), Some(Value::Float(b))) => Ok(a < b),
        (Value::Int(a), Some(Value::Float(b))) => Ok((*a as f64) < *b),
        (Value::Float(a), Some(Value::Int(b))) => Ok(*a < (*b as f64)),
        (Value::String(a), Some(Value::String(b))) => Ok(a < b),
        _ => Ok(false),
    }
}

fn test_le(value: &Value, other: Option<&Value>) -> Result<bool, RuntimeError> {
    match (value, other) {
        (Value::Int(a), Some(Value::Int(b))) => Ok(a <= b),
        (Value::Float(a), Some(Value::Float(b))) => Ok(a <= b),
        (Value::Int(a), Some(Value::Float(b))) => Ok((*a as f64) <= *b),
        (Value::Float(a), Some(Value::Int(b))) => Ok(*a <= (*b as f64)),
        (Value::String(a), Some(Value::String(b))) => Ok(a <= b),
        _ => Ok(false),
    }
}

fn test_gt(value: &Value, other: Option<&Value>) -> Result<bool, RuntimeError> {
    match (value, other) {
        (Value::Int(a), Some(Value::Int(b))) => Ok(a > b),
        (Value::Float(a), Some(Value::Float(b))) => Ok(a > b),
        (Value::Int(a), Some(Value::Float(b))) => Ok((*a as f64) > *b),
        (Value::Float(a), Some(Value::Int(b))) => Ok(*a > (*b as f64)),
        (Value::String(a), Some(Value::String(b))) => Ok(a > b),
        _ => Ok(false),
    }
}

fn test_ge(value: &Value, other: Option<&Value>) -> Result<bool, RuntimeError> {
    match (value, other) {
        (Value::Int(a), Some(Value::Int(b))) => Ok(a >= b),
        (Value::Float(a), Some(Value::Float(b))) => Ok(a >= b),
        (Value::Int(a), Some(Value::Float(b))) => Ok((*a as f64) >= *b),
        (Value::Float(a), Some(Value::Int(b))) => Ok(*a >= (*b as f64)),
        (Value::String(a), Some(Value::String(b))) => Ok(a >= b),
        _ => Ok(false),
    }
}

fn test_in(value: &Value, container: Option<&Value>) -> Result<bool, RuntimeError> {
    match container {
        Some(Value::List(items)) => Ok(items.iter().any(|v| values_equal(value, v))),
        Some(Value::String(s)) => match value {
            Value::String(needle) => Ok(s.contains(needle.as_str())),
            _ => Ok(false),
        },
        Some(Value::Object(map)) => match value {
            Value::String(key) => Ok(map.contains_key(key)),
            _ => Ok(false),
        },
        _ => Ok(false),
    }
}

fn test_lower(value: &Value) -> Result<bool, RuntimeError> {
    match value {
        Value::String(s) => Ok(s.chars().all(|c| !c.is_alphabetic() || c.is_lowercase())),
        _ => Ok(false),
    }
}

fn test_upper(value: &Value) -> Result<bool, RuntimeError> {
    match value {
        Value::String(s) => Ok(s.chars().all(|c| !c.is_alphabetic() || c.is_uppercase())),
        _ => Ok(false),
    }
}

fn test_sameas(value: &Value, other: Option<&Value>) -> Result<bool, RuntimeError> {
    // In Jinja2, sameas checks object identity. For our purposes, we'll use value equality
    match other {
        Some(other_val) => Ok(values_equal(value, other_val)),
        None => Ok(false),
    }
}

fn values_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Int(a), Value::Int(b)) => a == b,
        (Value::Float(a), Value::Float(b)) => (a - b).abs() < f64::EPSILON,
        (Value::Int(a), Value::Float(b)) | (Value::Float(b), Value::Int(a)) => {
            (*a as f64 - b).abs() < f64::EPSILON
        }
        (Value::String(a), Value::String(b)) => a == b,
        _ => false,
    }
}
