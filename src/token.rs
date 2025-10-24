use crate::span::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    Str(String),
    Int(i64),
    Float(f64),
    True,
    False,
    None,

    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Dot,
    Comma,
    Colon,
    Question, // ? for potential ternary parsing help
    Pipe,
    Tilde,
    Plus,
    Minus,
    Star,
    Slash,
    Slash2,
    Percent,
    EqEq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Assign,
    And,
    Or,
    Not,
    Is,
    In,
    NotKw, // to disambiguate "not in" vs unary not

    IfKw,
    ElseKw, // for conditional expression parsing

    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: Tok,
    pub span: Span,
}

impl Token {
    pub fn new(kind: Tok, span: Span) -> Self {
        Self { kind, span }
    }
}
