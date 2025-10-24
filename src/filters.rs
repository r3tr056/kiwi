use std::collections::HashMap;

use crate::runtime::RuntimeError;
use crate::value::Value;

pub fn apply_filter(
    name: &str,
    args: &[Value],
    kwargs: &HashMap<String, Value>,
) -> Result<Value, RuntimeError> {
    if args.is_empty() {
        return Err(RuntimeError {
            msg: "Filter requires at least one argument".into(),
        });
    }

    let value = &args[0];

    match name {
        "upper" => filter_upper(value),
        "lower" => filter_lower(value),
        "title" => filter_title(value),
        "capitalize" => filter_capitalize(value),
        "length" | "count" => filter_length(value),
        "default" => filter_default(value, args.get(1), kwargs),
        "trim" => filter_trim(value),
        "truncate" => filter_truncate(value, args.get(1), kwargs),
        "wordcount" => filter_wordcount(value),
        "replace" => filter_replace(value, args.get(1), args.get(2)),
        "join" => filter_join(value, args.get(1)),
        "reverse" => filter_reverse(value),
        "first" => filter_first(value),
        "last" => filter_last(value),
        "sort" => filter_sort(value, kwargs),
        "unique" => filter_unique(value),
        "abs" => filter_abs(value),
        "int" => filter_int(value),
        "float" => filter_float(value),
        "string" => filter_string(value),
        "list" => filter_list(value),
        "safe" => Ok(value.clone()), // HTML escaping handled elsewhere
        "escape" => Ok(value.clone()), // HTML escaping handled elsewhere
        "striptags" => filter_striptags(value),
        "urlencode" => filter_urlencode(value),
        "tojson" | "to_json" => filter_tojson(value),
        "dictsort" => filter_dictsort(value, kwargs),
        "sum" => filter_sum(value, args.get(1)),
        "min" => filter_min(value),
        "max" => filter_max(value),
        "round" => filter_round(value, args.get(1)),
        "center" => filter_center(value, args.get(1)),
        "slice" => filter_slice(value, args.get(1), args.get(2)),
        _ => Err(RuntimeError {
            msg: format!("Unknown filter: {}", name),
        }),
    }
}

fn filter_upper(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::String(s) => Ok(Value::String(s.to_uppercase())),
        _ => Ok(value.clone()),
    }
}

fn filter_lower(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::String(s) => Ok(Value::String(s.to_lowercase())),
        _ => Ok(value.clone()),
    }
}

fn filter_title(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::String(s) => {
            let mut result = String::new();
            let mut capitalize_next = true;
            for c in s.chars() {
                if c.is_alphanumeric() {
                    if capitalize_next {
                        result.push_str(&c.to_uppercase().to_string());
                        capitalize_next = false;
                    } else {
                        result.push_str(&c.to_lowercase().to_string());
                    }
                } else {
                    result.push(c);
                    capitalize_next = true;
                }
            }
            Ok(Value::String(result))
        }
        _ => Ok(value.clone()),
    }
}

fn filter_capitalize(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::String(s) => {
            let mut chars = s.chars();
            match chars.next() {
                None => Ok(Value::String(String::new())),
                Some(first) => {
                    let rest: String = chars.as_str().to_lowercase();
                    Ok(Value::String(format!("{}{}", first.to_uppercase(), rest)))
                }
            }
        }
        _ => Ok(value.clone()),
    }
}

fn filter_length(value: &Value) -> Result<Value, RuntimeError> {
    match value.len() {
        Some(len) => Ok(Value::Int(len as i64)),
        None => Ok(Value::Int(0)),
    }
}

fn filter_default(
    value: &Value,
    default: Option<&Value>,
    kwargs: &HashMap<String, Value>,
) -> Result<Value, RuntimeError> {
    let default_val = default
        .or_else(|| kwargs.get("default"))
        .ok_or_else(|| RuntimeError {
            msg: "default filter requires a default value".into(),
        })?;

    let boolean = kwargs
        .get("boolean")
        .and_then(|v| match v {
            Value::Bool(b) => Some(*b),
            _ => None,
        })
        .unwrap_or(false);

    if boolean {
        if value.truthy() {
            Ok(value.clone())
        } else {
            Ok(default_val.clone())
        }
    } else {
        match value {
            Value::Null => Ok(default_val.clone()),
            _ => Ok(value.clone()),
        }
    }
}

fn filter_trim(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::String(s) => Ok(Value::String(s.trim().to_string())),
        _ => Ok(value.clone()),
    }
}

fn filter_truncate(
    value: &Value,
    length: Option<&Value>,
    kwargs: &HashMap<String, Value>,
) -> Result<Value, RuntimeError> {
    match value {
        Value::String(s) => {
            let len = length
                .or_else(|| kwargs.get("length"))
                .and_then(|v| match v {
                    Value::Int(i) => Some(*i as usize),
                    _ => None,
                })
                .unwrap_or(255);

            let killwords = kwargs
                .get("killwords")
                .and_then(|v| match v {
                    Value::Bool(b) => Some(*b),
                    _ => None,
                })
                .unwrap_or(false);

            let end = kwargs
                .get("end")
                .and_then(|v| match v {
                    Value::String(s) => Some(s.clone()),
                    _ => None,
                })
                .unwrap_or_else(|| "...".to_string());

            if s.len() <= len {
                Ok(Value::String(s.clone()))
            } else {
                let truncated = if killwords {
                    &s[..len]
                } else {
                    // Find last space before len
                    match s[..len].rfind(' ') {
                        Some(pos) => &s[..pos],
                        None => &s[..len],
                    }
                };
                Ok(Value::String(format!("{}{}", truncated, end)))
            }
        }
        _ => Ok(value.clone()),
    }
}

fn filter_wordcount(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::String(s) => {
            let count = s.split_whitespace().count();
            Ok(Value::Int(count as i64))
        }
        _ => Ok(Value::Int(0)),
    }
}

fn filter_replace(
    value: &Value,
    old: Option<&Value>,
    new: Option<&Value>,
) -> Result<Value, RuntimeError> {
    match value {
        Value::String(s) => {
            let old_str = match old {
                Some(Value::String(o)) => o,
                _ => {
                    return Err(RuntimeError {
                        msg: "replace filter requires old value as second argument".into(),
                    })
                }
            };
            let new_str = match new {
                Some(Value::String(n)) => n,
                _ => {
                    return Err(RuntimeError {
                        msg: "replace filter requires new value as third argument".into(),
                    })
                }
            };
            Ok(Value::String(s.replace(old_str, new_str)))
        }
        _ => Ok(value.clone()),
    }
}

fn filter_join(value: &Value, sep: Option<&Value>) -> Result<Value, RuntimeError> {
    match value {
        Value::List(items) => {
            let separator = match sep {
                Some(Value::String(s)) => s.clone(),
                _ => "".to_string(),
            };
            let strings: Vec<String> = items.iter().map(|v| v.render()).collect();
            Ok(Value::String(strings.join(&separator)))
        }
        _ => Ok(value.clone()),
    }
}

fn filter_reverse(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::List(items) => {
            let mut reversed = items.clone();
            reversed.reverse();
            Ok(Value::List(reversed))
        }
        Value::String(s) => {
            let reversed: String = s.chars().rev().collect();
            Ok(Value::String(reversed))
        }
        _ => Ok(value.clone()),
    }
}

fn filter_first(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::List(items) => Ok(items.first().cloned().unwrap_or(Value::Null)),
        Value::String(s) => Ok(s
            .chars()
            .next()
            .map(|c| Value::String(c.to_string()))
            .unwrap_or(Value::Null)),
        _ => Ok(Value::Null),
    }
}

fn filter_last(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::List(items) => Ok(items.last().cloned().unwrap_or(Value::Null)),
        Value::String(s) => Ok(s
            .chars()
            .last()
            .map(|c| Value::String(c.to_string()))
            .unwrap_or(Value::Null)),
        _ => Ok(Value::Null),
    }
}

fn filter_sort(value: &Value, kwargs: &HashMap<String, Value>) -> Result<Value, RuntimeError> {
    match value {
        Value::List(items) => {
            let reverse = kwargs
                .get("reverse")
                .and_then(|v| match v {
                    Value::Bool(b) => Some(*b),
                    _ => None,
                })
                .unwrap_or(false);

            let mut sorted = items.clone();
            sorted.sort_by(|a, b| {
                let cmp = match (a, b) {
                    (Value::Int(x), Value::Int(y)) => x.cmp(y),
                    (Value::Float(x), Value::Float(y)) => {
                        x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal)
                    }
                    (Value::String(x), Value::String(y)) => x.cmp(y),
                    _ => std::cmp::Ordering::Equal,
                };
                if reverse {
                    cmp.reverse()
                } else {
                    cmp
                }
            });
            Ok(Value::List(sorted))
        }
        _ => Ok(value.clone()),
    }
}

fn filter_unique(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::List(items) => {
            let mut seen = Vec::new();
            let mut unique = Vec::new();
            for item in items {
                let item_str = item.render();
                if !seen.contains(&item_str) {
                    seen.push(item_str);
                    unique.push(item.clone());
                }
            }
            Ok(Value::List(unique))
        }
        _ => Ok(value.clone()),
    }
}

fn filter_abs(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::Int(i) => Ok(Value::Int(i.abs())),
        Value::Float(f) => Ok(Value::Float(f.abs())),
        _ => Ok(value.clone()),
    }
}

fn filter_int(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::Int(i) => Ok(Value::Int(*i)),
        Value::Float(f) => Ok(Value::Int(*f as i64)),
        Value::String(s) => s
            .parse::<i64>()
            .map(Value::Int)
            .or_else(|_| Ok(Value::Int(0))),
        Value::Bool(true) => Ok(Value::Int(1)),
        Value::Bool(false) => Ok(Value::Int(0)),
        _ => Ok(Value::Int(0)),
    }
}

fn filter_float(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::Float(f) => Ok(Value::Float(*f)),
        Value::Int(i) => Ok(Value::Float(*i as f64)),
        Value::String(s) => s
            .parse::<f64>()
            .map(Value::Float)
            .or_else(|_| Ok(Value::Float(0.0))),
        _ => Ok(Value::Float(0.0)),
    }
}

fn filter_string(value: &Value) -> Result<Value, RuntimeError> {
    Ok(Value::String(value.render()))
}

fn filter_list(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::List(items) => Ok(Value::List(items.clone())),
        Value::String(s) => Ok(Value::List(
            s.chars().map(|c| Value::String(c.to_string())).collect(),
        )),
        _ => Ok(Value::List(vec![value.clone()])),
    }
}

fn filter_striptags(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::String(s) => {
            let mut result = String::new();
            let mut in_tag = false;
            for c in s.chars() {
                match c {
                    '<' => in_tag = true,
                    '>' => in_tag = false,
                    _ if !in_tag => result.push(c),
                    _ => {}
                }
            }
            Ok(Value::String(result))
        }
        _ => Ok(value.clone()),
    }
}

fn filter_urlencode(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::String(s) => {
            let encoded: String = s
                .chars()
                .map(|c| {
                    if c.is_alphanumeric() || c == '-' || c == '_' || c == '.' || c == '~' {
                        c.to_string()
                    } else {
                        format!("%{:02X}", c as u8)
                    }
                })
                .collect();
            Ok(Value::String(encoded))
        }
        _ => Ok(value.clone()),
    }
}

fn filter_tojson(value: &Value) -> Result<Value, RuntimeError> {
    let json = value.to_json();
    match serde_json::to_string(&json) {
        Ok(s) => Ok(Value::String(s)),
        Err(_) => Err(RuntimeError {
            msg: "Failed to serialize to JSON".into(),
        }),
    }
}

fn filter_dictsort(
    value: &Value,
    kwargs: &HashMap<String, Value>,
) -> Result<Value, RuntimeError> {
    match value {
        Value::Object(map) => {
            let by_value = kwargs
                .get("by")
                .and_then(|v| match v {
                    Value::String(s) => Some(s == "value"),
                    _ => None,
                })
                .unwrap_or(false);

            let reverse = kwargs
                .get("reverse")
                .and_then(|v| match v {
                    Value::Bool(b) => Some(*b),
                    _ => None,
                })
                .unwrap_or(false);

            let mut pairs: Vec<(String, Value)> = map.iter().map(|(k, v)| (k.clone(), v.clone())).collect();

            pairs.sort_by(|a, b| {
                let cmp = if by_value {
                    a.1.render().cmp(&b.1.render())
                } else {
                    a.0.cmp(&b.0)
                };
                if reverse {
                    cmp.reverse()
                } else {
                    cmp
                }
            });

            let result: Vec<Value> = pairs
                .into_iter()
                .map(|(k, v)| Value::List(vec![Value::String(k), v]))
                .collect();

            Ok(Value::List(result))
        }
        _ => Ok(value.clone()),
    }
}

fn filter_sum(value: &Value, start: Option<&Value>) -> Result<Value, RuntimeError> {
    match value {
        Value::List(items) => {
            let mut sum = match start {
                Some(Value::Int(i)) => *i as f64,
                Some(Value::Float(f)) => *f,
                _ => 0.0,
            };

            for item in items {
                match item {
                    Value::Int(i) => sum += *i as f64,
                    Value::Float(f) => sum += f,
                    _ => {}
                }
            }

            if sum.fract() == 0.0 {
                Ok(Value::Int(sum as i64))
            } else {
                Ok(Value::Float(sum))
            }
        }
        _ => Ok(Value::Int(0)),
    }
}

fn filter_min(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::List(items) => {
            let mut min_val: Option<&Value> = None;
            for item in items {
                if min_val.is_none() {
                    min_val = Some(item);
                } else if let Some(current_min) = min_val {
                    match (current_min, item) {
                        (Value::Int(a), Value::Int(b)) if b < a => min_val = Some(item),
                        (Value::Float(a), Value::Float(b)) if b < a => min_val = Some(item),
                        _ => {}
                    }
                }
            }
            Ok(min_val.cloned().unwrap_or(Value::Null))
        }
        _ => Ok(value.clone()),
    }
}

fn filter_max(value: &Value) -> Result<Value, RuntimeError> {
    match value {
        Value::List(items) => {
            let mut max_val: Option<&Value> = None;
            for item in items {
                if max_val.is_none() {
                    max_val = Some(item);
                } else if let Some(current_max) = max_val {
                    match (current_max, item) {
                        (Value::Int(a), Value::Int(b)) if b > a => max_val = Some(item),
                        (Value::Float(a), Value::Float(b)) if b > a => max_val = Some(item),
                        _ => {}
                    }
                }
            }
            Ok(max_val.cloned().unwrap_or(Value::Null))
        }
        _ => Ok(value.clone()),
    }
}

fn filter_round(value: &Value, precision: Option<&Value>) -> Result<Value, RuntimeError> {
    let prec = match precision {
        Some(Value::Int(i)) => *i as i32,
        _ => 0,
    };

    match value {
        Value::Float(f) => {
            let multiplier = 10_f64.powi(prec);
            let rounded = (f * multiplier).round() / multiplier;
            if prec == 0 {
                Ok(Value::Int(rounded as i64))
            } else {
                Ok(Value::Float(rounded))
            }
        }
        Value::Int(i) => Ok(Value::Int(*i)),
        _ => Ok(value.clone()),
    }
}

fn filter_center(value: &Value, width: Option<&Value>) -> Result<Value, RuntimeError> {
    match value {
        Value::String(s) => {
            let w = match width {
                Some(Value::Int(i)) => *i as usize,
                _ => s.len(),
            };

            if s.len() >= w {
                Ok(Value::String(s.clone()))
            } else {
                let pad_total = w - s.len();
                let pad_left = pad_total / 2;
                let pad_right = pad_total - pad_left;
                let result = format!("{}{}{}", " ".repeat(pad_left), s, " ".repeat(pad_right));
                Ok(Value::String(result))
            }
        }
        _ => Ok(value.clone()),
    }
}

fn filter_slice(
    value: &Value,
    slices: Option<&Value>,
    fill_with: Option<&Value>,
) -> Result<Value, RuntimeError> {
    match value {
        Value::List(items) => {
            let n = match slices {
                Some(Value::Int(i)) => *i as usize,
                _ => 1,
            };

            if n == 0 {
                return Ok(Value::List(vec![]));
            }

            let chunk_size = (items.len() + n - 1) / n;
            let mut result = Vec::new();

            for i in 0..n {
                let start = i * chunk_size;
                let end = ((i + 1) * chunk_size).min(items.len());
                
                if start < items.len() {
                    let mut chunk = items[start..end].to_vec();
                    
                    // Fill incomplete chunks if fill_with is provided
                    if let Some(fill) = fill_with {
                        while chunk.len() < chunk_size {
                            chunk.push(fill.clone());
                        }
                    }
                    
                    result.push(Value::List(chunk));
                }
            }

            Ok(Value::List(result))
        }
        _ => Ok(value.clone()),
    }
}
