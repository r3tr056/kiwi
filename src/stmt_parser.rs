use std::fmt;

use crate::ast::*;
use crate::expr_parser::ExprParser;
use crate::templ_lexer::Frag;

#[derive(Debug, Clone)]
pub struct ParseError {
    pub msg: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.msg)
    }
}

impl std::error::Error for ParseError {}

pub struct StmtParser {
    frags: Vec<Frag>,
    pos: usize,
}

impl StmtParser {
    pub fn new(frags: Vec<Frag>) -> Self {
        Self { frags, pos: 0 }
    }

    fn at_end(&self) -> bool {
        self.pos >= self.frags.len()
    }
    fn peek(&self) -> Option<&Frag> {
        self.frags.get(self.pos)
    }
    fn bump(&mut self) {
        self.pos += 1;
    }

    pub fn parse(mut self) -> Result<Template, ParseError> {
        let nodes = self.parse_nodes_until(&[])?;
        Ok(Template { nodes })
    }

    fn parse_nodes_until(&mut self, end_tags: &[&str]) -> Result<Vec<Node>, ParseError> {
        let mut nodes = Vec::new();
        while !self.at_end() {
            match self.peek().cloned() {
                Some(Frag::Text(t)) => {
                    self.bump();
                    nodes.push(Node::Text(t));
                }
                Some(Frag::Var { src, .. }) => {
                    self.bump();
                    let expr = parse_expr(&src)?;
                    nodes.push(Node::Output(expr));
                }
                Some(Frag::Block { src, .. }) => {
                    // check if this is an end tag we should stop at
                    if is_any_end(&src, end_tags) {
                        break;
                    }
                    self.bump();
                    let parts = split_ws(&src);
                    if parts.is_empty() {
                        continue;
                    }
                    match parts[0] {
                        "if" => nodes.push(self.parse_if(&src)?),
                        "for" => nodes.push(self.parse_for(&src)?),
                        "block" => nodes.push(self.parse_block(&src)?),
                        "extends" => nodes.push(self.parse_extends(&src)?),
                        "include" => nodes.push(self.parse_include(&src)?),
                        "import" => nodes.push(self.parse_import(&src)?),
                        "from" => nodes.push(self.parse_from_import(&src)?),
                        "with" => nodes.push(self.parse_with(&src)?),
                        "set" => nodes.push(self.parse_set(&src)?),
                        "macro" => nodes.push(self.parse_macro(&src)?),
                        "call" => nodes.push(self.parse_call(&src)?),
                        "raw" => nodes.push(self.parse_raw()?),
                        "filter" => nodes.push(self.parse_filter_block(&src)?),
                        "do" => nodes.push(self.parse_do(&src)?),
                        _ => {
                            return Err(ParseError {
                                msg: format!("unknown tag '{}'", parts[0]),
                            });
                        }
                    }
                }
                None => break,
            }
        }
        Ok(nodes)
    }

    fn parse_if(&mut self, open_src: &str) -> Result<Node, ParseError> {
        let cond_src = open_src.trim_start_matches("if").trim();
        let cond = parse_expr(cond_src)?;
        let body = self.parse_nodes_until(&["elif", "else", "endif"])?;
        let mut elifs = Vec::new();
        let mut else_body = None;

        loop {
            match self.peek() {
                Some(Frag::Block { src, .. }) if src.starts_with("elif") => {
                    let e = parse_expr(src.trim_start_matches("elif").trim())?;
                    self.bump();
                    let b = self.parse_nodes_until(&["elif", "else", "endif"])?;
                    elifs.push((e, b));
                }
                Some(Frag::Block { src, .. }) if src.trim() == "else" => {
                    self.bump();
                    else_body = Some(self.parse_nodes_until(&["endif"])?);
                }
                _ => break,
            }
        }
        self.expect_end("endif")?;
        Ok(Node::If {
            cond,
            body,
            elifs,
            else_body,
        })
    }

    fn parse_for(&mut self, open_src: &str) -> Result<Node, ParseError> {
        // supports: {% for a in b %}, {% for a,b in b %}, {% for x in seq recursive %}...
        let rest = open_src.trim_start_matches("for").trim();
        let (target_src, iter_src, recursive) = parse_for_header(rest)?;
        let target = parse_target(target_src)?;
        let iter = parse_expr(iter_src)?;
        let body = self.parse_nodes_until(&["else", "endfor"])?;
        let mut else_body = None;
        if let Some(Frag::Block { src, .. }) = self.peek() {
            if src.trim() == "else" {
                self.bump();
                else_body = Some(self.parse_nodes_until(&["endfor"])?);
            }
        }
        self.expect_end("endfor")?;
        Ok(Node::For {
            target,
            iter,
            body,
            else_body,
            recursive,
        })
    }

    fn parse_block(&mut self, open_src: &str) -> Result<Node, ParseError> {
        let name = open_src.trim_start_matches("block").trim().to_string();
        let body = self.parse_nodes_until(&["endblock"])?;
        // endblock may have optional name
        if let Some(Frag::Block { src, .. }) = self.peek() {
            if src.starts_with("endblock") {
                self.bump();
            } else {
                return Err(ParseError {
                    msg: "expected endblock".into(),
                });
            }
        } else {
            return Err(ParseError {
                msg: "expected endblock".into(),
            });
        }
        Ok(Node::Block {
            name,
            body,
            scoped: false,
        })
    }

    fn parse_extends(&mut self, open_src: &str) -> Result<Node, ParseError> {
        let parent = parse_expr(open_src.trim_start_matches("extends").trim())?;
        Ok(Node::Extends { parent })
    }

    fn parse_include(&mut self, open_src: &str) -> Result<Node, ParseError> {
        // include expr [ignore missing] [with context|without context]
        let mut rest = open_src.trim_start_matches("include").trim().to_string();
        let (tpl_expr, after) = take_first_expr(&rest)?;
        rest = after.to_string();
        let template = parse_expr(&tpl_expr)?;
        let mut ignore_missing = false;
        let mut with_context = true;
        let mut words = split_ws(&rest);
        while let Some(w) = words.first().cloned() {
            match w {
                "ignore" => {
                    if words.get(1) == Some(&"missing") {
                        ignore_missing = true;
                        words.drain(0..2);
                    } else {
                        break;
                    }
                }
                "with" => {
                    if words.get(1) == Some(&"context") {
                        with_context = true;
                        words.drain(0..2);
                    } else {
                        break;
                    }
                }
                "without" => {
                    if words.get(1) == Some(&"context") {
                        with_context = false;
                        words.drain(0..2);
                    } else {
                        break;
                    }
                }
                _ => break,
            }
        }
        Ok(Node::Include {
            template,
            ignore_missing,
            with_context,
        })
    }

    fn parse_import(&mut self, open_src: &str) -> Result<Node, ParseError> {
        // import "tpl" as name
        let rest = open_src.trim_start_matches("import").trim();
        let (tpl_expr, after) = take_first_expr(rest)?;
        let template = parse_expr(&tpl_expr)?;
        let after = after.trim();
        let parts = split_ws(after);
        if parts.get(0) != Some(&"as") || parts.get(1).is_none() {
            return Err(ParseError {
                msg: "import expects: import TEMPLATE as NAME".into(),
            });
        }
        let as_name = parts[1].to_string();
        Ok(Node::Import { template, as_name })
    }

    fn parse_from_import(&mut self, open_src: &str) -> Result<Node, ParseError> {
        // from "tpl" import a, b as c [with context]
        let rest = open_src.trim_start_matches("from").trim();
        let (tpl_expr, after) = take_first_expr(rest)?;
        let template = parse_expr(&tpl_expr)?;
        let mut words = split_ws(after.trim());
        if words.get(0) != Some(&"import") {
            return Err(ParseError {
                msg: "expected 'import'".into(),
            });
        }
        words.remove(0);
        // collect names until "with context" or end
        let mut buf = words.join(" ");
        let with_ctx = if buf.contains(" with context") {
            buf = buf.replace(" with context", "");
            true
        } else {
            false
        };
        let mut names = Vec::new();
        for part in buf.split(',') {
            let p = part.trim();
            if p.is_empty() {
                continue;
            }
            if let Some((n, a)) = p.split_once(" as ") {
                names.push((n.trim().to_string(), Some(a.trim().to_string())));
            } else {
                names.push((p.to_string(), None));
            }
        }
        Ok(Node::FromImport {
            template,
            names,
            with_context: with_ctx,
        })
    }

    fn parse_with(&mut self, open_src: &str) -> Result<Node, ParseError> {
        // with a=1, b=expr ... endwith
        let rest = open_src.trim_start_matches("with").trim();
        let mut assigns = Vec::new();
        if !rest.is_empty() {
            for pair in rest.split(',') {
                let pair = pair.trim();
                if pair.is_empty() {
                    continue;
                }
                let (name, expr) = pair.split_once('=').ok_or(ParseError {
                    msg: "malformed with assignment".into(),
                })?;
                assigns.push((name.trim().to_string(), parse_expr(expr.trim())?));
            }
        }
        let body = self.parse_nodes_until(&["endwith"])?;
        self.expect_end("endwith")?;
        Ok(Node::With {
            assignments: assigns,
            body,
        })
    }

    fn parse_set(&mut self, open_src: &str) -> Result<Node, ParseError> {
        // set x = expr  |  set a,b = expr  |  set x %}...{% endset
        let rest = open_src.trim_start_matches("set").trim();
        if rest.contains("%}") || rest.is_empty() {
            // Not in this path; open_src has only content, no %}; for block form detect by next tag end
        }
        if rest.contains('=') {
            let (lhs, rhs) = rest.split_once('=').ok_or(ParseError {
                msg: "expected '='".into(),
            })?;
            let targets = parse_targets(lhs.trim())?;
            let value = parse_expr(rhs.trim())?;
            Ok(Node::Set {
                targets,
                value,
                block_body: None,
            })
        } else {
            // block form: {% set x %} ... {% endset %}
            let targets = parse_targets(rest)?;
            let body = self.parse_nodes_until(&["endset"])?;
            self.expect_end("endset")?;
            // in Jinja block set captures rendered string as value
            Ok(Node::Set {
                targets,
                value: Expr::Lit(Lit::Str(String::new())),
                block_body: Some(body),
            })
        }
    }

    fn parse_macro(&mut self, open_src: &str) -> Result<Node, ParseError> {
        // macro name(param=default, ...)
        let rest = open_src.trim_start_matches("macro").trim();
        let lp = rest.find('(').ok_or(ParseError {
            msg: "macro missing '('".into(),
        })?;
        let name = rest[..lp].trim().to_string();
        let rp = rest[lp + 1..].rfind(')').ok_or(ParseError {
            msg: "macro missing ')'".into(),
        })? + lp
            + 1;
        let inside = &rest[lp + 1..rp];
        let mut params = Vec::new();
        let mut kwargs = Vec::new();
        for item in inside.split(',') {
            let s = item.trim();
            if s.is_empty() {
                continue;
            }
            if let Some((p, d)) = s.split_once('=') {
                params.push(p.trim().to_string());
                kwargs.push((p.trim().to_string(), parse_expr(d.trim())?));
            } else {
                params.push(s.to_string());
            }
        }
        let body = self.parse_nodes_until(&["endmacro"])?;
        self.expect_end("endmacro")?;
        Ok(Node::Macro {
            name,
            params,
            kwargs,
            body,
            caller: false,
        })
    }

    fn parse_call(&mut self, open_src: &str) -> Result<Node, ParseError> {
        // call(func(args...)) ... endcall
        let mac_expr = parse_expr(open_src.trim_start_matches("call").trim())?;
        let body = self.parse_nodes_until(&["endcall"])?;
        self.expect_end("endcall")?;
        Ok(Node::Call {
            macro_expr: mac_expr,
            args: Vec::new(),
            kwargs: Vec::new(),
            body,
        })
    }

    fn parse_filter_block(&mut self, open_src: &str) -> Result<Node, ParseError> {
        // filter name(args, kwargs) ... endfilter
        let rest = open_src.trim_start_matches("filter").trim();
        let expr = parse_expr(rest)?;
        let (name, args, kwargs) = match expr {
            Expr::Name(name) => (name, Vec::new(), Vec::new()),
            Expr::Call { func, args, kwargs } => match *func {
                Expr::Name(name) => (name, args, kwargs),
                _ => {
                    return Err(ParseError {
                        msg: "filter block requires simple name".into(),
                    });
                }
            },
            _ => {
                return Err(ParseError {
                    msg: "filter block requires filter name".into(),
                });
            }
        };
        let body = self.parse_nodes_until(&["endfilter"])?;
        self.expect_end("endfilter")?;
        Ok(Node::FilterBlock {
            name,
            args,
            kwargs,
            body,
        })
    }

    fn parse_do(&mut self, open_src: &str) -> Result<Node, ParseError> {
        let expr = parse_expr(open_src.trim_start_matches("do").trim())?;
        Ok(Node::Do { expr })
    }

    fn parse_raw(&mut self) -> Result<Node, ParseError> {
        let mut buf = String::new();
        loop {
            match self.peek() {
                Some(Frag::Block { src, .. }) if src.trim() == "endraw" => {
                    self.bump();
                    break;
                }
                Some(Frag::Text(t)) => {
                    buf.push_str(t);
                    self.bump();
                }
                Some(Frag::Var { src, .. }) => {
                    buf.push_str("{{ ");
                    buf.push_str(src);
                    buf.push_str(" }}");
                    self.bump();
                }
                Some(Frag::Block { src, .. }) => {
                    buf.push_str("{% ");
                    buf.push_str(src);
                    buf.push_str(" %}");
                    self.bump();
                }
                None => {
                    return Err(ParseError {
                        msg: "unterminated raw".into(),
                    });
                }
            }
        }
        Ok(Node::Raw(buf))
    }

    fn expect_end(&mut self, tag: &str) -> Result<(), ParseError> {
        if let Some(Frag::Block { src, .. }) = self.peek() {
            if src.trim_start().starts_with(tag) {
                self.bump();
                return Ok(());
            }
        }
        Err(ParseError {
            msg: format!("expected {}", tag),
        })
    }
}

// Helpers

fn is_any_end(src: &str, end_tags: &[&str]) -> bool {
    if end_tags.is_empty() {
        return false;
    }
    let mut iter = src.trim().split_whitespace();
    if let Some(head) = iter.next() {
        end_tags.iter().any(|tag| *tag == head)
    } else {
        false
    }
}

fn split_ws(s: &str) -> Vec<&str> {
    s.split_whitespace().collect()
}

fn parse_expr(s: &str) -> Result<Expr, ParseError> {
    let mut p = ExprParser::new(s);
    p.parse_expr().map_err(|e| ParseError {
        msg: format!("{e}"),
    })
}

// Parse for header: "a,b in seq [recursive]"
fn parse_for_header(s: &str) -> Result<(&str, &str, bool), ParseError> {
    let mut parts = s.splitn(2, " in ");
    let target = parts
        .next()
        .ok_or(ParseError {
            msg: "for missing target".into(),
        })?
        .trim();
    let rest = parts.next().ok_or(ParseError {
        msg: "for missing 'in'".into(),
    })?;
    let (iter_src, recursive) = if let Some(idx) = rest.rfind(" recursive") {
        (&rest[..idx], true)
    } else {
        (rest, false)
    };
    Ok((target, iter_src.trim(), recursive))
}

fn parse_target(s: &str) -> Result<LoopTarget, ParseError> {
    let s = s.trim();
    if s.starts_with('(') && s.ends_with(')') {
        let inner = &s[1..s.len() - 1];
        let parts = inner.split(',').map(|p| p.trim()).filter(|p| !p.is_empty());
        let mut v = Vec::new();
        for p in parts {
            v.push(parse_target(p)?);
        }
        Ok(LoopTarget::Tuple(v))
    } else if s.contains(',') {
        let parts = s.split(',').map(|p| p.trim()).filter(|p| !p.is_empty());
        Ok(LoopTarget::Tuple(
            parts.map(|p| LoopTarget::Name(p.to_string())).collect(),
        ))
    } else {
        Ok(LoopTarget::Name(s.to_string()))
    }
}

fn parse_targets(s: &str) -> Result<Vec<LoopTarget>, ParseError> {
    if s.contains(',') && !(s.starts_with('(') && s.ends_with(')')) {
        Ok(s.split(',')
            .map(|p| LoopTarget::Name(p.trim().to_string()))
            .collect())
    } else {
        Ok(vec![parse_target(s)?])
    }
}

// Extract first expression token string (heuristic).
fn take_first_expr(input: &str) -> Result<(String, &str), ParseError> {
    let mut depth = 0isize;
    let mut in_str = false;
    let mut str_delim = '\0';
    for (i, ch) in input.char_indices() {
        match ch {
            '\'' | '"' if !in_str => {
                in_str = true;
                str_delim = ch;
            }
            c if in_str && c == str_delim => {
                in_str = false;
            }
            '(' | '[' | '{' if !in_str => depth += 1,
            ')' | ']' | '}' if !in_str => depth -= 1,
            ' ' if depth == 0 && !in_str => {
                let expr = input[..i].to_string();
                let rest = &input[i..];
                return Ok((expr, rest));
            }
            _ => {}
        }
    }
    Ok((input.trim().to_string(), ""))
}
