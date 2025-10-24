use std::collections::HashMap;

use crate::ast::*;
use crate::error::SyntaxError;
use crate::stmt_parser::{ParseError, StmtParser};
use crate::templ_lexer::{TemplLexer, TemplLexerOptions};
use crate::value::Value;
use crate::filters;
use crate::tests as test_funcs;

#[derive(Debug)]
pub struct RuntimeError {
    pub msg: String,
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

impl std::error::Error for RuntimeError {}

impl From<ParseError> for RuntimeError {
    fn from(e: ParseError) -> Self {
        RuntimeError {
            msg: format!("Parse error: {}", e.msg),
        }
    }
}

impl From<SyntaxError> for RuntimeError {
    fn from(e: SyntaxError) -> Self {
        RuntimeError {
            msg: format!("Syntax error: {}", e),
        }
    }
}

pub struct Context {
    scopes: Vec<HashMap<String, Value>>,
}

impl Context {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    pub fn from_map(vars: HashMap<String, Value>) -> Self {
        Self { scopes: vec![vars] }
    }

    pub fn get(&self, name: &str) -> Option<Value> {
        for scope in self.scopes.iter().rev() {
            if let Some(val) = scope.get(name) {
                return Some(val.clone());
            }
        }
        None
    }

    pub fn set(&mut self, name: String, value: Value) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, value);
        }
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }
}

pub struct Engine {
    templates: HashMap<String, Template>,
    opts: TemplLexerOptions,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            templates: HashMap::new(),
            opts: TemplLexerOptions::default(),
        }
    }

    pub fn with_options(opts: TemplLexerOptions) -> Self {
        Self {
            templates: HashMap::new(),
            opts,
        }
    }

    pub fn add_template(&mut self, name: String, source: &str) -> Result<(), RuntimeError> {
        let lexer = TemplLexer::new(source, self.opts.clone());
        let frags = lexer.tokenize();
        let parser = StmtParser::new(frags);
        let template = parser.parse()?;
        self.templates.insert(name, template);
        Ok(())
    }

    pub fn render(
        &self,
        template_name: &str,
        context: &mut Context,
    ) -> Result<String, RuntimeError> {
        let template = self
            .templates
            .get(template_name)
            .ok_or_else(|| RuntimeError {
                msg: format!("Template '{}' not found", template_name),
            })?;
        
        let mut output = String::new();
        self.render_nodes(&template.nodes, context, &mut output)?;
        Ok(output)
    }

    pub fn render_string(
        &self,
        source: &str,
        context: &mut Context,
    ) -> Result<String, RuntimeError> {
        let lexer = TemplLexer::new(source, self.opts.clone());
        let frags = lexer.tokenize();
        let parser = StmtParser::new(frags);
        let template = parser.parse()?;
        
        let mut output = String::new();
        self.render_nodes(&template.nodes, context, &mut output)?;
        Ok(output)
    }

    fn render_nodes(
        &self,
        nodes: &[Node],
        context: &mut Context,
        output: &mut String,
    ) -> Result<(), RuntimeError> {
        for node in nodes {
            self.render_node(node, context, output)?;
        }
        Ok(())
    }

    fn render_node(
        &self,
        node: &Node,
        context: &mut Context,
        output: &mut String,
    ) -> Result<(), RuntimeError> {
        match node {
            Node::Text(text) => {
                output.push_str(text);
            }
            Node::Output(expr) => {
                let value = self.eval_expr(expr, context)?;
                output.push_str(&value.render());
            }
            Node::If { cond, body, elifs, else_body } => {
                let cond_val = self.eval_expr(cond, context)?;
                if cond_val.truthy() {
                    self.render_nodes(body, context, output)?;
                } else {
                    let mut matched = false;
                    for (elif_cond, elif_body) in elifs {
                        let elif_val = self.eval_expr(elif_cond, context)?;
                        if elif_val.truthy() {
                            self.render_nodes(elif_body, context, output)?;
                            matched = true;
                            break;
                        }
                    }
                    if !matched {
                        if let Some(else_nodes) = else_body {
                            self.render_nodes(else_nodes, context, output)?;
                        }
                    }
                }
            }
            Node::For { target, iter, body, else_body, recursive: _ } => {
                let iter_val = self.eval_expr(iter, context)?;
                let items = match &iter_val {
                    Value::List(items) => items.clone(),
                    Value::String(s) => s.chars().map(|c| Value::String(c.to_string())).collect(),
                    Value::Object(map) => {
                        // If target is a tuple, iterate as key-value pairs
                        if matches!(target, LoopTarget::Tuple(_)) {
                            map.iter()
                                .map(|(k, v)| Value::List(vec![Value::String(k.clone()), v.clone()]))
                                .collect()
                        } else {
                            // Otherwise, just iterate values
                            map.values().cloned().collect()
                        }
                    }
                    _ => vec![],
                };

                if items.is_empty() {
                    if let Some(else_nodes) = else_body {
                        self.render_nodes(else_nodes, context, output)?;
                    }
                } else {
                    context.push_scope();
                    
                    for (idx, item) in items.iter().enumerate() {
                        // Set loop variables
                        context.set("loop".to_string(), self.create_loop_context(idx, items.len()));
                        self.assign_target(target, item.clone(), context)?;
                        self.render_nodes(body, context, output)?;
                    }
                    
                    context.pop_scope();
                }
            }
            Node::With { assignments, body } => {
                context.push_scope();
                for (name, expr) in assignments {
                    let value = self.eval_expr(expr, context)?;
                    context.set(name.clone(), value);
                }
                self.render_nodes(body, context, output)?;
                context.pop_scope();
            }
            Node::Set { targets, value, block_body } => {
                let val = if let Some(block_nodes) = block_body {
                    let mut captured = String::new();
                    self.render_nodes(block_nodes, context, &mut captured)?;
                    Value::String(captured)
                } else {
                    self.eval_expr(value, context)?
                };
                
                for target in targets {
                    self.assign_target(target, val.clone(), context)?;
                }
            }
            Node::Do { expr } => {
                self.eval_expr(expr, context)?;
            }
            Node::FilterBlock { name, args, kwargs, body } => {
                let mut captured = String::new();
                self.render_nodes(body, context, &mut captured)?;
                
                let mut filter_args = vec![Value::String(captured)];
                for arg in args {
                    filter_args.push(self.eval_expr(arg, context)?);
                }
                
                let mut filter_kwargs = HashMap::new();
                for (k, v) in kwargs {
                    filter_kwargs.insert(k.clone(), self.eval_expr(v, context)?);
                }
                
                let result = filters::apply_filter(name, &filter_args, &filter_kwargs)?;
                output.push_str(&result.render());
            }
            Node::Block { name: _, body, scoped: _ } => {
                // Basic block rendering (inheritance not yet implemented)
                self.render_nodes(body, context, output)?;
            }
            Node::Extends { parent: _ } => {
                // Template inheritance not yet fully implemented
            }
            Node::Include { template, ignore_missing, with_context: _ } => {
                let template_name_val = self.eval_expr(template, context)?;
                let template_name = match template_name_val {
                    Value::String(s) => s,
                    _ => return Err(RuntimeError { msg: "Include template name must be string".into() }),
                };
                
                if let Some(tpl) = self.templates.get(&template_name) {
                    let mut include_output = String::new();
                    self.render_nodes(&tpl.nodes, context, &mut include_output)?;
                    output.push_str(&include_output);
                } else if !ignore_missing {
                    return Err(RuntimeError { msg: format!("Template '{}' not found", template_name) });
                }
            }
            Node::Import { template: _, as_name: _ } => {
                // Import/macro system not yet fully implemented
            }
            Node::FromImport { template: _, names: _, with_context: _ } => {
                // Import/macro system not yet fully implemented
            }
            Node::Macro { name: _, params: _, kwargs: _, body: _, caller: _ } => {
                // Macros not yet fully implemented
            }
            Node::Call { macro_expr: _, args: _, kwargs: _, body: _ } => {
                // Macro calls not yet fully implemented
            }
            Node::Raw(text) => {
                output.push_str(text);
            }
        }
        Ok(())
    }

    fn eval_expr(&self, expr: &Expr, context: &mut Context) -> Result<Value, RuntimeError> {
        match expr {
            Expr::Lit(lit) => Ok(self.eval_lit(lit)),
            Expr::Name(name) => {
                context.get(name).ok_or_else(|| RuntimeError {
                    msg: format!("Variable '{}' not found", name),
                })
            }
            Expr::Attr(obj_expr, attr) => {
                let obj = self.eval_expr(obj_expr, context)?;
                // Return Null for missing attributes instead of error (Django-like behavior)
                Ok(obj.get_attr(attr).unwrap_or(Value::Null))
            }
            Expr::Index(obj_expr, index_expr) => {
                let obj = self.eval_expr(obj_expr, context)?;
                let index = self.eval_expr(index_expr, context)?;
                obj.index(&index).ok_or_else(|| RuntimeError {
                    msg: "Index out of bounds or invalid".into(),
                })
            }
            Expr::Slice { value, start, end, step } => {
                let val = self.eval_expr(value, context)?;
                let start_idx = if let Some(s) = start {
                    match self.eval_expr(s, context)? {
                        Value::Int(i) => Some(i as isize),
                        _ => None,
                    }
                } else {
                    None
                };
                let end_idx = if let Some(e) = end {
                    match self.eval_expr(e, context)? {
                        Value::Int(i) => Some(i as isize),
                        _ => None,
                    }
                } else {
                    None
                };
                let _ = step; // Step not yet implemented
                
                self.slice_value(&val, start_idx, end_idx)
            }
            Expr::Call { func, args, kwargs } => {
                let func_val = self.eval_expr(func, context)?;
                let _ = (func_val, args, kwargs); // Function calls not yet fully implemented
                Ok(Value::Null)
            }
            Expr::Filter { expr, name, args, kwargs } => {
                // Special handling for 'default' filter with undefined variables
                if name == "default" && !args.is_empty() {
                    if let Expr::Name(var_name) = expr.as_ref() {
                        if context.get(var_name).is_none() {
                            // Variable undefined, return default value
                            return self.eval_expr(&args[0], context);
                        }
                    }
                }
                
                let val = self.eval_expr(expr, context)?;
                let mut filter_args = vec![val];
                for arg in args {
                    filter_args.push(self.eval_expr(arg, context)?);
                }
                
                let mut filter_kwargs = HashMap::new();
                for (k, v) in kwargs {
                    filter_kwargs.insert(k.clone(), self.eval_expr(v, context)?);
                }
                
                filters::apply_filter(name, &filter_args, &filter_kwargs)
            }
            Expr::Test { expr, name, args, kwargs } => {
                // Special handling for 'defined' and 'undefined' tests
                // They check variable existence without evaluating
                if (name == "defined" || name == "undefined") && args.is_empty() && kwargs.is_empty() {
                    if let Expr::Name(var_name) = expr.as_ref() {
                        let is_defined = context.get(var_name).is_some();
                        let result = if name == "defined" { is_defined } else { !is_defined };
                        return Ok(Value::Bool(result));
                    }
                }
                
                let val = self.eval_expr(expr, context)?;
                let mut test_args = vec![val];
                for arg in args {
                    test_args.push(self.eval_expr(arg, context)?);
                }
                
                let mut test_kwargs = HashMap::new();
                for (k, v) in kwargs {
                    test_kwargs.insert(k.clone(), self.eval_expr(v, context)?);
                }
                
                let result = test_funcs::apply_test(name, &test_args, &test_kwargs)?;
                Ok(Value::Bool(result))
            }
            Expr::BinOp(left, op, right) => {
                let lval = self.eval_expr(left, context)?;
                let rval = self.eval_expr(right, context)?;
                self.eval_binop(&lval, op, &rval)
            }
            Expr::UnOp(op, expr) => {
                let val = self.eval_expr(expr, context)?;
                self.eval_unop(op, &val)
            }
            Expr::Conditional { then_expr, cond, else_expr } => {
                let cond_val = self.eval_expr(cond, context)?;
                if cond_val.truthy() {
                    self.eval_expr(then_expr, context)
                } else {
                    self.eval_expr(else_expr, context)
                }
            }
            Expr::List(items) => {
                let mut values = Vec::new();
                for item in items {
                    values.push(self.eval_expr(item, context)?);
                }
                Ok(Value::List(values))
            }
            Expr::Tuple(items) => {
                let mut values = Vec::new();
                for item in items {
                    values.push(self.eval_expr(item, context)?);
                }
                Ok(Value::List(values)) // Tuples represented as lists
            }
            Expr::Dict(pairs) => {
                let mut map = HashMap::new();
                for (k, v) in pairs {
                    let key = self.eval_expr(k, context)?;
                    let val = self.eval_expr(v, context)?;
                    let key_str = match key {
                        Value::String(s) => s,
                        Value::Int(i) => i.to_string(),
                        _ => return Err(RuntimeError { msg: "Dict keys must be strings or integers".into() }),
                    };
                    map.insert(key_str, val);
                }
                Ok(Value::Object(map))
            }
        }
    }

    fn eval_lit(&self, lit: &Lit) -> Value {
        match lit {
            Lit::Str(s) => Value::String(s.clone()),
            Lit::Int(i) => Value::Int(*i),
            Lit::Float(f) => Value::Float(*f),
            Lit::Bool(b) => Value::Bool(*b),
            Lit::None => Value::Null,
        }
    }

    fn eval_binop(&self, left: &Value, op: &BinOp, right: &Value) -> Result<Value, RuntimeError> {
        match op {
            BinOp::Or => Ok(Value::Bool(left.truthy() || right.truthy())),
            BinOp::And => Ok(Value::Bool(left.truthy() && right.truthy())),
            BinOp::Eq => Ok(Value::Bool(self.values_equal(left, right))),
            BinOp::Ne => Ok(Value::Bool(!self.values_equal(left, right))),
            BinOp::Lt => self.compare_values(left, right, |cmp| cmp < 0),
            BinOp::Le => self.compare_values(left, right, |cmp| cmp <= 0),
            BinOp::Gt => self.compare_values(left, right, |cmp| cmp > 0),
            BinOp::Ge => self.compare_values(left, right, |cmp| cmp >= 0),
            BinOp::In => {
                match right {
                    Value::List(items) => {
                        Ok(Value::Bool(items.iter().any(|v| self.values_equal(left, v))))
                    }
                    Value::String(s) => {
                        if let Value::String(needle) = left {
                            Ok(Value::Bool(s.contains(needle.as_str())))
                        } else {
                            Ok(Value::Bool(false))
                        }
                    }
                    Value::Object(map) => {
                        if let Value::String(key) = left {
                            Ok(Value::Bool(map.contains_key(key)))
                        } else {
                            Ok(Value::Bool(false))
                        }
                    }
                    _ => Ok(Value::Bool(false)),
                }
            }
            BinOp::NotIn => {
                let in_result = self.eval_binop(left, &BinOp::In, right)?;
                if let Value::Bool(b) = in_result {
                    Ok(Value::Bool(!b))
                } else {
                    Ok(Value::Bool(false))
                }
            }
            BinOp::Add => self.add_values(left, right),
            BinOp::Sub => self.numeric_op(left, right, |a, b| (a - b) as f64, |a, b| a - b),
            BinOp::Mul => self.mul_values(left, right),
            BinOp::Div => self.numeric_op(left, right, |a, b| a as f64 / b as f64, |a, b| a / b),
            BinOp::FloorDiv => self.numeric_op(left, right, |a, b| (a / b) as f64, |a, b| a / b),
            BinOp::Mod => self.numeric_op(left, right, |a, b| (a % b) as f64, |a, b| a % b),
            BinOp::Concat => {
                let l_str = left.render();
                let r_str = right.render();
                Ok(Value::String(format!("{}{}", l_str, r_str)))
            }
        }
    }

    fn eval_unop(&self, op: &UnOp, val: &Value) -> Result<Value, RuntimeError> {
        match op {
            UnOp::Not => Ok(Value::Bool(!val.truthy())),
            UnOp::Neg => match val {
                Value::Int(i) => Ok(Value::Int(-i)),
                Value::Float(f) => Ok(Value::Float(-f)),
                _ => Err(RuntimeError { msg: "Cannot negate non-numeric value".into() }),
            },
            UnOp::Plus => match val {
                Value::Int(_) | Value::Float(_) => Ok(val.clone()),
                _ => Err(RuntimeError { msg: "Cannot apply unary plus to non-numeric value".into() }),
            },
        }
    }

    fn values_equal(&self, left: &Value, right: &Value) -> bool {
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

    fn compare_values<F>(&self, left: &Value, right: &Value, cmp: F) -> Result<Value, RuntimeError>
    where
        F: Fn(i32) -> bool,
    {
        let ordering = match (left, right) {
            (Value::Int(a), Value::Int(b)) => a.cmp(b) as i32,
            (Value::Float(a), Value::Float(b)) => {
                if a < b { -1 } else if a > b { 1 } else { 0 }
            }
            (Value::Int(a), Value::Float(b)) => {
                let a_f = *a as f64;
                if a_f < *b { -1 } else if a_f > *b { 1 } else { 0 }
            }
            (Value::Float(a), Value::Int(b)) => {
                let b_f = *b as f64;
                if a < &b_f { -1 } else if a > &b_f { 1 } else { 0 }
            }
            (Value::String(a), Value::String(b)) => a.cmp(b) as i32,
            _ => return Err(RuntimeError { msg: "Cannot compare incompatible types".into() }),
        };
        Ok(Value::Bool(cmp(ordering)))
    }

    fn add_values(&self, left: &Value, right: &Value) -> Result<Value, RuntimeError> {
        match (left, right) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
            (Value::Int(a), Value::Float(b)) | (Value::Float(b), Value::Int(a)) => {
                Ok(Value::Float(*a as f64 + b))
            }
            (Value::String(a), Value::String(b)) => Ok(Value::String(format!("{}{}", a, b))),
            (Value::List(a), Value::List(b)) => {
                let mut result = a.clone();
                result.extend(b.clone());
                Ok(Value::List(result))
            }
            _ => Err(RuntimeError { msg: "Cannot add incompatible types".into() }),
        }
    }

    fn mul_values(&self, left: &Value, right: &Value) -> Result<Value, RuntimeError> {
        match (left, right) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
            (Value::Int(a), Value::Float(b)) | (Value::Float(b), Value::Int(a)) => {
                Ok(Value::Float(*a as f64 * b))
            }
            (Value::String(s), Value::Int(n)) | (Value::Int(n), Value::String(s)) => {
                if *n < 0 {
                    Ok(Value::String(String::new()))
                } else {
                    Ok(Value::String(s.repeat(*n as usize)))
                }
            }
            (Value::List(items), Value::Int(n)) | (Value::Int(n), Value::List(items)) => {
                if *n < 0 {
                    Ok(Value::List(vec![]))
                } else {
                    let mut result = Vec::new();
                    for _ in 0..*n {
                        result.extend(items.clone());
                    }
                    Ok(Value::List(result))
                }
            }
            _ => Err(RuntimeError { msg: "Cannot multiply incompatible types".into() }),
        }
    }

    fn numeric_op<F, G>(
        &self,
        left: &Value,
        right: &Value,
        int_op: F,
        float_op: G,
    ) -> Result<Value, RuntimeError>
    where
        F: Fn(i64, i64) -> f64,
        G: Fn(f64, f64) -> f64,
    {
        match (left, right) {
            (Value::Int(a), Value::Int(b)) => {
                if *b == 0 {
                    return Err(RuntimeError { msg: "Division by zero".into() });
                }
                Ok(Value::Float(int_op(*a, *b)))
            }
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(float_op(*a, *b))),
            (Value::Int(a), Value::Float(b)) => Ok(Value::Float(float_op(*a as f64, *b))),
            (Value::Float(a), Value::Int(b)) => Ok(Value::Float(float_op(*a, *b as f64))),
            _ => Err(RuntimeError { msg: "Numeric operation requires numeric types".into() }),
        }
    }

    fn slice_value(
        &self,
        val: &Value,
        start: Option<isize>,
        end: Option<isize>,
    ) -> Result<Value, RuntimeError> {
        match val {
            Value::String(s) => {
                let chars: Vec<char> = s.chars().collect();
                let len = chars.len() as isize;
                let start_idx = start.unwrap_or(0);
                let end_idx = end.unwrap_or(len);
                
                let normalized_start = if start_idx < 0 { (len + start_idx).max(0) } else { start_idx.min(len) };
                let normalized_end = if end_idx < 0 { (len + end_idx).max(0) } else { end_idx.min(len) };
                
                if normalized_start >= normalized_end {
                    Ok(Value::String(String::new()))
                } else {
                    let result: String = chars[normalized_start as usize..normalized_end as usize]
                        .iter()
                        .collect();
                    Ok(Value::String(result))
                }
            }
            Value::List(items) => {
                let len = items.len() as isize;
                let start_idx = start.unwrap_or(0);
                let end_idx = end.unwrap_or(len);
                
                let normalized_start = if start_idx < 0 { (len + start_idx).max(0) } else { start_idx.min(len) };
                let normalized_end = if end_idx < 0 { (len + end_idx).max(0) } else { end_idx.min(len) };
                
                if normalized_start >= normalized_end {
                    Ok(Value::List(vec![]))
                } else {
                    Ok(Value::List(items[normalized_start as usize..normalized_end as usize].to_vec()))
                }
            }
            _ => Err(RuntimeError { msg: "Cannot slice non-sequence type".into() }),
        }
    }

    fn assign_target(
        &self,
        target: &LoopTarget,
        value: Value,
        context: &mut Context,
    ) -> Result<(), RuntimeError> {
        match target {
            LoopTarget::Name(name) => {
                context.set(name.clone(), value);
                Ok(())
            }
            LoopTarget::Tuple(targets) => {
                match value {
                    Value::List(items) => {
                        if items.len() != targets.len() {
                            return Err(RuntimeError {
                                msg: format!(
                                    "Cannot unpack {} items into {} variables",
                                    items.len(),
                                    targets.len()
                                ),
                            });
                        }
                        for (target, item) in targets.iter().zip(items.iter()) {
                            self.assign_target(target, item.clone(), context)?;
                        }
                        Ok(())
                    }
                    _ => Err(RuntimeError {
                        msg: "Cannot unpack non-list value".into(),
                    }),
                }
            }
        }
    }

    fn create_loop_context(&self, index: usize, length: usize) -> Value {
        let mut map = HashMap::new();
        map.insert("index".to_string(), Value::Int(index as i64 + 1));
        map.insert("index0".to_string(), Value::Int(index as i64));
        map.insert("revindex".to_string(), Value::Int((length - index) as i64));
        map.insert("revindex0".to_string(), Value::Int((length - index - 1) as i64));
        map.insert("first".to_string(), Value::Bool(index == 0));
        map.insert("last".to_string(), Value::Bool(index == length - 1));
        map.insert("length".to_string(), Value::Int(length as i64));
        Value::Object(map)
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}
