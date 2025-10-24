use crate::error::{SyntaxError, SyntaxErrorKind};
use crate::span::Span;
use crate::token::{Tok, Token};

pub struct ExprLexer<'a> {
    s: &'a [u8],
    i: usize,
    line: u32,
    col: u32,
}

impl<'a> ExprLexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            s: src.as_bytes(),
            i: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }
    fn bump(&mut self) -> Option<u8> {
        let c = self.peek()?;
        self.i += 1;
        if c == b'\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn span_start(&self) -> Span {
        Span::new(self.i, self.i, self.line, self.col)
    }

    fn make_span(&self, start: Span) -> Span {
        Span::new(start.start, self.i, start.line, start.col)
    }

    fn skip_ws(&mut self) {
        while let Some(c) = self.peek() {
            if matches!(c, b' ' | b'\t' | b'\r' | b'\n') {
                self.bump();
            } else {
                break;
            }
        }
    }

    fn ident_or_kw(&mut self) -> Token {
        let start = self.span_start();
        self.bump();
        while let Some(c) = self.peek() {
            let ch = c as char;
            if ch.is_ascii_alphanumeric() || ch == '_' {
                self.bump();
            } else {
                break;
            }
        }
        let span = self.make_span(start);
        let s = std::str::from_utf8(&self.s[span.start..span.end]).unwrap();
        let kind = match s {
            "true" => Tok::True,
            "false" => Tok::False,
            "none" | "None" => Tok::None,
            "and" => Tok::And,
            "or" => Tok::Or,
            "not" => Tok::NotKw,
            "is" => Tok::Is,
            "in" => Tok::In,
            "if" => Tok::IfKw,
            "else" => Tok::ElseKw,
            _ => Tok::Ident(s.to_string()),
        };
        Token::new(kind, span)
    }

    fn number(&mut self) -> Result<Token, SyntaxError> {
        let start = self.span_start();
        let mut seen_dot = false;
        while let Some(c) = self.peek() {
            let ch = c as char;
            if ch.is_ascii_digit() {
                self.bump();
            } else if c == b'.' && !seen_dot {
                seen_dot = true;
                self.bump();
            } else {
                break;
            }
        }
        let span = self.make_span(start);
        let txt = std::str::from_utf8(&self.s[span.start..span.end]).unwrap();
        let kind = if seen_dot {
            Tok::Float(
                txt.parse()
                    .map_err(|_| SyntaxError::new(SyntaxErrorKind::InvalidNumber, span))?,
            )
        } else {
            Tok::Int(
                txt.parse()
                    .map_err(|_| SyntaxError::new(SyntaxErrorKind::InvalidNumber, span))?,
            )
        };
        Ok(Token::new(kind, span))
    }

    fn string(&mut self) -> Result<Token, SyntaxError> {
        let start = self.span_start();
        let quote = self.bump().unwrap();
        let mut out = String::new();
        while let Some(c) = self.peek() {
            self.bump();
            if c == quote {
                let span = self.make_span(start);
                return Ok(Token::new(Tok::Str(out), span));
            }
            if c == b'\\' {
                if let Some(esc) = self.peek() {
                    self.bump();
                    match esc {
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'"' => out.push('"'),
                        b'\'' => out.push('\''),
                        b'\\' => out.push('\\'),
                        _ => {
                            return Err(SyntaxError::new(
                                SyntaxErrorKind::InvalidEscape,
                                self.make_span(start),
                            ));
                        }
                    }
                } else {
                    return Err(SyntaxError::new(
                        SyntaxErrorKind::Unterminated,
                        self.make_span(start),
                    ));
                }
            } else {
                out.push(c as char);
            }
        }
        Err(SyntaxError::new(
            SyntaxErrorKind::Unterminated,
            self.make_span(start),
        ))
    }

    pub fn next_token(&mut self) -> Result<Token, SyntaxError> {
        self.skip_ws();
        let start = self.span_start();
        let Some(c) = self.peek() else {
            return Ok(Token::new(Tok::Eof, start));
        };
        // numbers
        if (c as char).is_ascii_digit() {
            return self.number();
        }
        // identifiers or keywords
        if (c as char).is_ascii_alphabetic() || c == b'_' {
            return Ok(self.ident_or_kw());
        }
        // strings
        if c == b'\'' || c == b'"' {
            return self.string();
        }

        // two-char ops
        let two = |a: u8, b: u8, k: Tok, this: &mut Self| -> Option<Token> {
            if this.peek()? == a {
                this.bump();
                if this.peek()? == b {
                    let sp = this.make_span(start);
                    this.bump();
                    return Some(Token::new(k, sp));
                } else {
                    this.i -= 1;
                    this.col -= 1; // rewind
                }
            }
            None
        };

        if let Some(t) = two(b'=', b'=', Tok::EqEq, self) {
            return Ok(t);
        }
        if let Some(t) = two(b'!', b'=', Tok::Ne, self) {
            return Ok(t);
        }
        if let Some(t) = two(b'<', b'=', Tok::Le, self) {
            return Ok(t);
        }
        if let Some(t) = two(b'>', b'=', Tok::Ge, self) {
            return Ok(t);
        }
        if let Some(t) = two(b'/', b'/', Tok::Slash2, self) {
            return Ok(t);
        }

        // single-char
        let k = match c {
            b'(' => Tok::LParen,
            b')' => Tok::RParen,
            b'[' => Tok::LBracket,
            b']' => Tok::RBracket,
            b'{' => Tok::LBrace,
            b'}' => Tok::RBrace,
            b'.' => Tok::Dot,
            b',' => Tok::Comma,
            b':' => Tok::Colon,
            b'?' => Tok::Question,
            b'|' => Tok::Pipe,
            b'~' => Tok::Tilde,
            b'+' => Tok::Plus,
            b'-' => Tok::Minus,
            b'*' => Tok::Star,
            b'/' => Tok::Slash,
            b'%' => Tok::Percent,
            b'=' => Tok::Assign,
            b'<' => Tok::Lt,
            b'>' => Tok::Gt,
            _ => {
                return Err(SyntaxError::new(
                    SyntaxErrorKind::Unexpected(format!("char {}", c as char)),
                    self.make_span(start),
                ));
            }
        };
        self.bump();
        Ok(Token::new(k, self.make_span(start)))
    }
}
