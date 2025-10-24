// src/expr_parser.rs
use crate::ast::{BinOp, Expr, Lit, UnOp};
use crate::error::{SyntaxError, SyntaxErrorKind};
use crate::expr_lexer::ExprLexer;
use crate::token::{Tok, Token};

pub struct ExprParser<'a> {
    lx: ExprLexer<'a>,
    look: Token,
}

impl<'a> ExprParser<'a> {
    pub fn new(src: &'a str) -> Self {
        let mut lx = ExprLexer::new(src);
        let look = lx.next_token().unwrap_or(Token {
            kind: Tok::Eof,
            span: crate::span::Span::new(0, 0, 1, 1),
        });
        Self { lx, look }
    }

    fn bump(&mut self) -> Result<(), SyntaxError> {
        self.look = self.lx.next_token()?;
        Ok(())
    }

    fn expect(&mut self, kind: Tok) -> Result<(), SyntaxError> {
        if self.look.kind == kind {
            self.bump()
        } else {
            Err(SyntaxError::new(
                SyntaxErrorKind::Expected {
                    expected: format!("{:?}", kind),
                    got: format!("{:?}", self.look.kind),
                },
                self.look.span,
            ))
        }
    }

    pub fn parse_expr(&mut self) -> Result<Expr, SyntaxError> {
        let e = self.parse_conditional()?;
        Ok(e)
    }

    fn parse_conditional(&mut self) -> Result<Expr, SyntaxError> {
        // "a if cond else b"
        let then = self.parse_or()?;
        if self.look.kind == Tok::IfKw {
            self.bump()?;
            let cond = self.parse_or()?;
            self.expect(Tok::ElseKw)?;
            let els = self.parse_or()?;
            return Ok(Expr::Conditional {
                then_expr: Box::new(then),
                cond: Box::new(cond),
                else_expr: Box::new(els),
            });
        }
        Ok(then)
    }

    fn parse_or(&mut self) -> Result<Expr, SyntaxError> {
        let mut lhs = self.parse_and()?;
        while matches!(self.look.kind, Tok::Or) {
            self.bump()?;
            let rhs = self.parse_and()?;
            lhs = Expr::BinOp(Box::new(lhs), BinOp::Or, Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<Expr, SyntaxError> {
        let mut lhs = self.parse_not()?;
        while matches!(self.look.kind, Tok::And) {
            self.bump()?;
            let rhs = self.parse_not()?;
            lhs = Expr::BinOp(Box::new(lhs), BinOp::And, Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_not(&mut self) -> Result<Expr, SyntaxError> {
        if matches!(self.look.kind, Tok::Not | Tok::NotKw) {
            self.bump()?;
            let e = self.parse_not()?;
            return Ok(Expr::UnOp(UnOp::Not, Box::new(e)));
        }
        self.parse_compare()
    }

    fn parse_compare(&mut self) -> Result<Expr, SyntaxError> {
        let mut lhs = self.parse_concat()?;
        loop {
            let op = match self.look.kind {
                Tok::EqEq => Some(BinOp::Eq),
                Tok::Ne => Some(BinOp::Ne),
                Tok::Lt => Some(BinOp::Lt),
                Tok::Le => Some(BinOp::Le),
                Tok::Gt => Some(BinOp::Gt),
                Tok::Ge => Some(BinOp::Ge),
                Tok::In => Some(BinOp::In),
                Tok::Is => {
                    // tests are parsed in postfix phase; here just break
                    None
                }
                Tok::NotKw => {
                    // not in
                    // lookahead for "in"
                    let save = self.look.clone();
                    self.bump()?;
                    if self.look.kind == Tok::In {
                        self.bump()?;
                        let rhs = self.parse_concat()?;
                        lhs = Expr::BinOp(Box::new(lhs), BinOp::NotIn, Box::new(rhs));
                        continue;
                    } else {
                        // treat as unary not fallback
                        self.look = save; // restore
                        None
                    }
                }
                _ => None,
            };
            if let Some(bin) = op {
                self.bump()?;
                let rhs = self.parse_concat()?;
                lhs = Expr::BinOp(Box::new(lhs), bin, Box::new(rhs));
            } else {
                break;
            }
        }
        Ok(lhs)
    }

    fn parse_concat(&mut self) -> Result<Expr, SyntaxError> {
        let mut lhs = self.parse_add_sub()?;
        while matches!(self.look.kind, Tok::Tilde) {
            self.bump()?;
            let rhs = self.parse_add_sub()?;
            lhs = Expr::BinOp(Box::new(lhs), BinOp::Concat, Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_add_sub(&mut self) -> Result<Expr, SyntaxError> {
        let mut lhs = self.parse_mul_div()?;
        loop {
            match self.look.kind {
                Tok::Plus => {
                    self.bump()?;
                    let rhs = self.parse_mul_div()?;
                    lhs = Expr::BinOp(Box::new(lhs), BinOp::Add, Box::new(rhs));
                }
                Tok::Minus => {
                    self.bump()?;
                    let rhs = self.parse_mul_div()?;
                    lhs = Expr::BinOp(Box::new(lhs), BinOp::Sub, Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_mul_div(&mut self) -> Result<Expr, SyntaxError> {
        let mut lhs = self.parse_unary()?;
        loop {
            match self.look.kind {
                Tok::Star => {
                    self.bump()?;
                    let rhs = self.parse_unary()?;
                    lhs = Expr::BinOp(Box::new(lhs), BinOp::Mul, Box::new(rhs));
                }
                Tok::Slash => {
                    self.bump()?;
                    let rhs = self.parse_unary()?;
                    lhs = Expr::BinOp(Box::new(lhs), BinOp::Div, Box::new(rhs));
                }
                Tok::Slash2 => {
                    self.bump()?;
                    let rhs = self.parse_unary()?;
                    lhs = Expr::BinOp(Box::new(lhs), BinOp::FloorDiv, Box::new(rhs));
                }
                Tok::Percent => {
                    self.bump()?;
                    let rhs = self.parse_unary()?;
                    lhs = Expr::BinOp(Box::new(lhs), BinOp::Mod, Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, SyntaxError> {
        match self.look.kind {
            Tok::Minus => {
                self.bump()?;
                let e = self.parse_unary()?;
                Ok(Expr::UnOp(UnOp::Neg, Box::new(e)))
            }
            Tok::Plus => {
                self.bump()?;
                let e = self.parse_unary()?;
                Ok(Expr::UnOp(UnOp::Plus, Box::new(e)))
            }
            Tok::Not | Tok::NotKw => {
                self.bump()?;
                let e = self.parse_unary()?;
                Ok(Expr::UnOp(UnOp::Not, Box::new(e)))
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, SyntaxError> {
        use Tok::*;
        match &self.look.kind {
            True => {
                self.bump()?;
                Ok(Expr::Lit(Lit::Bool(true)))
            }
            False => {
                self.bump()?;
                Ok(Expr::Lit(Lit::Bool(false)))
            }
            None => {
                self.bump()?;
                Ok(Expr::Lit(Lit::None))
            }
            Int(n) => {
                let v = *n;
                self.bump()?;
                Ok(Expr::Lit(Lit::Int(v)))
            }
            Float(x) => {
                let v = *x;
                self.bump()?;
                Ok(Expr::Lit(Lit::Float(v)))
            }
            Str(s) => {
                let v = s.clone();
                self.bump()?;
                Ok(Expr::Lit(Lit::Str(v)))
            }
            Ident(name) => {
                let n = name.clone();
                self.bump()?;
                Ok(Expr::Name(n))
            }
            LParen => {
                self.bump()?;
                // Could be tuple or parenthesized expr
                if self.look.kind == Tok::RParen {
                    self.bump()?;
                    return Ok(Expr::Tuple(vec![]));
                }
                let first = self.parse_expr()?;
                if self.look.kind == Tok::Comma {
                    // tuple
                    let mut items = vec![first];
                    while self.look.kind == Tok::Comma {
                        self.bump()?;
                        if self.look.kind == Tok::RParen {
                            break;
                        }
                        items.push(self.parse_expr()?);
                    }
                    self.expect(Tok::RParen)?;
                    Ok(Expr::Tuple(items))
                } else {
                    self.expect(Tok::RParen)?;
                    Ok(first)
                }
            }
            LBracket => {
                self.bump()?;
                let mut items = Vec::new();
                if self.look.kind != Tok::RBracket {
                    loop {
                        items.push(self.parse_expr()?);
                        if self.look.kind == Tok::Comma {
                            self.bump()?;
                            continue;
                        }
                        break;
                    }
                }
                self.expect(Tok::RBracket)?;
                Ok(Expr::List(items))
            }
            LBrace => {
                self.bump()?;
                let mut items = Vec::new();
                if self.look.kind != Tok::RBrace {
                    loop {
                        let k = self.parse_expr()?;
                        self.expect(Tok::Colon)?;
                        let v = self.parse_expr()?;
                        items.push((k, v));
                        if self.look.kind == Tok::Comma {
                            self.bump()?;
                            continue;
                        }
                        break;
                    }
                }
                self.expect(Tok::RBrace)?;
                Ok(Expr::Dict(items))
            }
            _ => Err(SyntaxError::new(
                SyntaxErrorKind::Unexpected(format!("{:?}", self.look.kind)),
                self.look.span,
            )),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, SyntaxError> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.look.kind.clone() {
                Tok::Dot => {
                    self.bump()?;
                    if let Tok::Ident(name) = self.look.kind.clone() {
                        self.bump()?;
                        expr = Expr::Attr(Box::new(expr), name);
                    } else {
                        return Err(SyntaxError::new(
                            SyntaxErrorKind::Expected {
                                expected: "identifier".into(),
                                got: format!("{:?}", self.look.kind),
                            },
                            self.look.span,
                        ));
                    }
                }
                Tok::LBracket => {
                    // index or slice
                    self.bump()?;
                    // general: parse start
                    let start_expr =
                        if self.look.kind != Tok::Colon && self.look.kind != Tok::RBracket {
                            Some(self.parse_expr()?)
                        } else {
                            None
                        };
                    let mut end_expr = None;
                    let mut step_expr = None;
                    if self.look.kind == Tok::Colon {
                        self.bump()?;
                        if self.look.kind != Tok::RBracket && self.look.kind != Tok::Colon {
                            end_expr = Some(self.parse_expr()?);
                        }
                        if self.look.kind == Tok::Colon {
                            self.bump()?;
                            if self.look.kind != Tok::RBracket {
                                step_expr = Some(self.parse_expr()?);
                            }
                        }
                        self.expect(Tok::RBracket)?;
                        expr = Expr::Slice {
                            value: Box::new(expr),
                            start: start_expr.map(Box::new),
                            end: end_expr.map(Box::new),
                            step: step_expr.map(Box::new),
                        };
                        continue;
                    } else {
                        // index
                        let idx = start_expr.ok_or_else(|| {
                            SyntaxError::new(
                                SyntaxErrorKind::Expected {
                                    expected: "expression".into(),
                                    got: format!("{:?}", self.look.kind),
                                },
                                self.look.span,
                            )
                        })?;
                        self.expect(Tok::RBracket)?;
                        expr = Expr::Index(Box::new(expr), Box::new(idx));
                        continue;
                    }
                }
                Tok::LParen => {
                    // call
                    self.bump()?;
                    let mut args = Vec::new();
                    let mut kwargs = Vec::new();
                    if self.look.kind != Tok::RParen {
                        loop {
                            if let Tok::Ident(_name) = self.look.kind.clone() {
                                // lookahead '='
                                let save = self.look.clone();
                                self.bump()?;
                                if self.look.kind == Tok::Assign {
                                    self.bump()?;
                                    let v = self.parse_expr()?;
                                    kwargs.push((
                                        if let Tok::Ident(n) = save.kind {
                                            n
                                        } else {
                                            unreachable!()
                                        },
                                        v,
                                    ));
                                } else {
                                    // positional argument starting with identifier
                                    let rest = Expr::Name(if let Tok::Ident(n) = save.kind {
                                        n
                                    } else {
                                        unreachable!()
                                    });
                                    // allow further postfix on this arg
                                    let mut sub = rest;
                                    loop {
                                        match self.look.kind {
                                            Tok::Dot
                                            | Tok::LBracket
                                            | Tok::LParen
                                            | Tok::Pipe
                                            | Tok::Is => {
                                                sub = self.parse_postfix_tail(sub)?;
                                            }
                                            _ => break,
                                        }
                                    }
                                    args.push(sub);
                                }
                            } else {
                                args.push(self.parse_expr()?);
                            }
                            if self.look.kind == Tok::Comma {
                                self.bump()?;
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect(Tok::RParen)?;
                    expr = Expr::Call {
                        func: Box::new(expr),
                        args,
                        kwargs,
                    };
                }
                Tok::Pipe => {
                    // filter pipeline: expr | name(args, kwargs)
                    self.bump()?;
                    let name = if let Tok::Ident(n) = self.look.kind.clone() {
                        self.bump()?;
                        n
                    } else {
                        return Err(SyntaxError::new(
                            SyntaxErrorKind::Expected {
                                expected: "filter name".into(),
                                got: format!("{:?}", self.look.kind),
                            },
                            self.look.span,
                        ));
                    };
                    let mut args = Vec::new();
                    let mut kwargs = Vec::new();
                    if self.look.kind == Tok::LParen {
                        self.bump()?;
                        if self.look.kind != Tok::RParen {
                            loop {
                                if let Tok::Ident(_k) = self.look.kind.clone() {
                                    // kw or positional
                                    let save = self.look.clone();
                                    self.bump()?;
                                    if self.look.kind == Tok::Assign {
                                        self.bump()?;
                                        let v = self.parse_expr()?;
                                        kwargs.push((
                                            if let Tok::Ident(n) = save.kind {
                                                n
                                            } else {
                                                unreachable!()
                                            },
                                            v,
                                        ));
                                    } else {
                                        // positional starting with ident; allow postfix
                                        let mut sub =
                                            Expr::Name(if let Tok::Ident(n) = save.kind {
                                                n
                                            } else {
                                                unreachable!()
                                            });
                                        loop {
                                            match self.look.kind {
                                                Tok::Dot
                                                | Tok::LBracket
                                                | Tok::LParen
                                                | Tok::Pipe
                                                | Tok::Is => {
                                                    sub = self.parse_postfix_tail(sub)?;
                                                }
                                                _ => break,
                                            }
                                        }
                                        args.push(sub);
                                    }
                                } else {
                                    args.push(self.parse_expr()?);
                                }
                                if self.look.kind == Tok::Comma {
                                    self.bump()?;
                                    continue;
                                }
                                break;
                            }
                        }
                        self.expect(Tok::RParen)?;
                    }
                    expr = Expr::Filter {
                        expr: Box::new(expr),
                        name,
                        args,
                        kwargs,
                    };
                }
                Tok::Is => {
                    // tests: expr is name(args, kwargs)
                    self.bump()?;
                    let name = if let Tok::Ident(n) = self.look.kind.clone() {
                        self.bump()?;
                        n
                    } else {
                        return Err(SyntaxError::new(
                            SyntaxErrorKind::Expected {
                                expected: "test name".into(),
                                got: format!("{:?}", self.look.kind),
                            },
                            self.look.span,
                        ));
                    };
                    let mut args = Vec::new();
                    let mut kwargs = Vec::new();
                    if self.look.kind == Tok::LParen {
                        self.bump()?;
                        if self.look.kind != Tok::RParen {
                            loop {
                                if let Tok::Ident(_k) = self.look.kind.clone() {
                                    let save = self.look.clone();
                                    self.bump()?;
                                    if self.look.kind == Tok::Assign {
                                        self.bump()?;
                                        let v = self.parse_expr()?;
                                        kwargs.push((
                                            if let Tok::Ident(n) = save.kind {
                                                n
                                            } else {
                                                unreachable!()
                                            },
                                            v,
                                        ));
                                    } else {
                                        let mut sub =
                                            Expr::Name(if let Tok::Ident(n) = save.kind {
                                                n
                                            } else {
                                                unreachable!()
                                            });
                                        loop {
                                            match self.look.kind {
                                                Tok::Dot
                                                | Tok::LBracket
                                                | Tok::LParen
                                                | Tok::Pipe
                                                | Tok::Is => {
                                                    sub = self.parse_postfix_tail(sub)?;
                                                }
                                                _ => break,
                                            }
                                        }
                                        args.push(sub);
                                    }
                                } else {
                                    args.push(self.parse_expr()?);
                                }
                                if self.look.kind == Tok::Comma {
                                    self.bump()?;
                                    continue;
                                }
                                break;
                            }
                        }
                        self.expect(Tok::RParen)?;
                    }
                    expr = Expr::Test {
                        expr: Box::new(expr),
                        name,
                        args,
                        kwargs,
                    };
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_postfix_tail(&mut self, head: Expr) -> Result<Expr, SyntaxError> {
        // helper for allowing postfix on arguments that started with identifier
        let mut expr = head;
        loop {
            match self.look.kind.clone() {
                Tok::Dot => {
                    self.bump()?;
                    if let Tok::Ident(name) = self.look.kind.clone() {
                        self.bump()?;
                        expr = Expr::Attr(Box::new(expr), name);
                    } else {
                        return Err(SyntaxError::new(
                            SyntaxErrorKind::Expected {
                                expected: "identifier".into(),
                                got: format!("{:?}", self.look.kind),
                            },
                            self.look.span,
                        ));
                    }
                }
                Tok::LBracket => {
                    self.bump()?;
                    // index or slice same as above (factor into function if preferred)
                    let start_expr =
                        if self.look.kind != Tok::Colon && self.look.kind != Tok::RBracket {
                            Some(self.parse_expr()?)
                        } else {
                            None
                        };
                    let mut end_expr = None;
                    let mut step_expr = None;
                    if self.look.kind == Tok::Colon {
                        self.bump()?;
                        if self.look.kind != Tok::RBracket && self.look.kind != Tok::Colon {
                            end_expr = Some(self.parse_expr()?);
                        }
                        if self.look.kind == Tok::Colon {
                            self.bump()?;
                            if self.look.kind != Tok::RBracket {
                                step_expr = Some(self.parse_expr()?);
                            }
                        }
                        self.expect(Tok::RBracket)?;
                        expr = Expr::Slice {
                            value: Box::new(expr),
                            start: start_expr.map(Box::new),
                            end: end_expr.map(Box::new),
                            step: step_expr.map(Box::new),
                        };
                    } else {
                        let idx = start_expr.ok_or_else(|| {
                            SyntaxError::new(
                                SyntaxErrorKind::Expected {
                                    expected: "expression".into(),
                                    got: format!("{:?}", self.look.kind),
                                },
                                self.look.span,
                            )
                        })?;
                        self.expect(Tok::RBracket)?;
                        expr = Expr::Index(Box::new(expr), Box::new(idx));
                    }
                }
                Tok::LParen => {
                    self.bump()?;
                    let mut args = Vec::new();
                    let mut kwargs = Vec::new();
                    if self.look.kind != Tok::RParen {
                        loop {
                            if let Tok::Ident(_name) = self.look.kind.clone() {
                                let save = self.look.clone();
                                self.bump()?;
                                if self.look.kind == Tok::Assign {
                                    self.bump()?;
                                    let v = self.parse_expr()?;
                                    kwargs.push((
                                        if let Tok::Ident(n) = save.kind {
                                            n
                                        } else {
                                            unreachable!()
                                        },
                                        v,
                                    ));
                                } else {
                                    let mut sub = Expr::Name(if let Tok::Ident(n) = save.kind {
                                        n
                                    } else {
                                        unreachable!()
                                    });
                                    loop {
                                        match self.look.kind {
                                            Tok::Dot
                                            | Tok::LBracket
                                            | Tok::LParen
                                            | Tok::Pipe
                                            | Tok::Is => {
                                                sub = self.parse_postfix_tail(sub)?;
                                            }
                                            _ => break,
                                        }
                                    }
                                    args.push(sub);
                                }
                            } else {
                                args.push(self.parse_expr()?);
                            }
                            if self.look.kind == Tok::Comma {
                                self.bump()?;
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect(Tok::RParen)?;
                    expr = Expr::Call {
                        func: Box::new(expr),
                        args,
                        kwargs,
                    };
                }
                Tok::Pipe => {
                    self.bump()?;
                    let name = if let Tok::Ident(n) = self.look.kind.clone() {
                        self.bump()?;
                        n
                    } else {
                        return Err(SyntaxError::new(
                            SyntaxErrorKind::Expected {
                                expected: "filter name".into(),
                                got: format!("{:?}", self.look.kind),
                            },
                            self.look.span,
                        ));
                    };
                    let mut args = Vec::new();
                    let mut kwargs = Vec::new();
                    if self.look.kind == Tok::LParen {
                        self.bump()?;
                        if self.look.kind != Tok::RParen {
                            loop {
                                if let Tok::Ident(_k) = self.look.kind.clone() {
                                    let save = self.look.clone();
                                    self.bump()?;
                                    if self.look.kind == Tok::Assign {
                                        self.bump()?;
                                        let v = self.parse_expr()?;
                                        kwargs.push((
                                            if let Tok::Ident(n) = save.kind {
                                                n
                                            } else {
                                                unreachable!()
                                            },
                                            v,
                                        ));
                                    } else {
                                        let mut sub =
                                            Expr::Name(if let Tok::Ident(n) = save.kind {
                                                n
                                            } else {
                                                unreachable!()
                                            });
                                        loop {
                                            match self.look.kind {
                                                Tok::Dot
                                                | Tok::LBracket
                                                | Tok::LParen
                                                | Tok::Pipe
                                                | Tok::Is => {
                                                    sub = self.parse_postfix_tail(sub)?;
                                                }
                                                _ => break,
                                            }
                                        }
                                        args.push(sub);
                                    }
                                } else {
                                    args.push(self.parse_expr()?);
                                }
                                if self.look.kind == Tok::Comma {
                                    self.bump()?;
                                    continue;
                                }
                                break;
                            }
                        }
                        self.expect(Tok::RParen)?;
                    }
                    expr = Expr::Filter {
                        expr: Box::new(expr),
                        name,
                        args,
                        kwargs,
                    };
                }
                Tok::Is => {
                    self.bump()?;
                    let name = if let Tok::Ident(n) = self.look.kind.clone() {
                        self.bump()?;
                        n
                    } else {
                        return Err(SyntaxError::new(
                            SyntaxErrorKind::Expected {
                                expected: "test name".into(),
                                got: format!("{:?}", self.look.kind),
                            },
                            self.look.span,
                        ));
                    };
                    let mut args = Vec::new();
                    let mut kwargs = Vec::new();
                    if self.look.kind == Tok::LParen {
                        self.bump()?;
                        if self.look.kind != Tok::RParen {
                            loop {
                                if let Tok::Ident(_k) = self.look.kind.clone() {
                                    let save = self.look.clone();
                                    self.bump()?;
                                    if self.look.kind == Tok::Assign {
                                        self.bump()?;
                                        let v = self.parse_expr()?;
                                        kwargs.push((
                                            if let Tok::Ident(n) = save.kind {
                                                n
                                            } else {
                                                unreachable!()
                                            },
                                            v,
                                        ));
                                    } else {
                                        let mut sub =
                                            Expr::Name(if let Tok::Ident(n) = save.kind {
                                                n
                                            } else {
                                                unreachable!()
                                            });
                                        loop {
                                            match self.look.kind {
                                                Tok::Dot
                                                | Tok::LBracket
                                                | Tok::LParen
                                                | Tok::Pipe
                                                | Tok::Is => {
                                                    sub = self.parse_postfix_tail(sub)?;
                                                }
                                                _ => break,
                                            }
                                        }
                                        args.push(sub);
                                    }
                                } else {
                                    args.push(self.parse_expr()?);
                                }
                                if self.look.kind == Tok::Comma {
                                    self.bump()?;
                                    continue;
                                }
                                break;
                            }
                        }
                        self.expect(Tok::RParen)?;
                    }
                    expr = Expr::Test {
                        expr: Box::new(expr),
                        name,
                        args,
                        kwargs,
                    };
                }
                _ => break,
            }
        }
        Ok(expr)
    }
}
