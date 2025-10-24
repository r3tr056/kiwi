use crate::span::Span;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SyntaxErrorKind {
    #[error("unexpected token: {0}")]
    Unexpected(String),
    #[error("expected {expected}, got {got}")]
    Expected { expected: String, got: String },
    #[error("unterminated literal")]
    Unterminated,
    #[error("invalid number")]
    InvalidNumber,
    #[error("invalid escape sequence")]
    InvalidEscape,
}

#[derive(Debug, Error)]
#[error("{kind} at {span:?}")]
pub struct SyntaxError {
    pub kind: SyntaxErrorKind,
    pub span: Span,
}

impl SyntaxError {
    pub fn new(kind: SyntaxErrorKind, span: Span) -> Self {
        Self { kind, span }
    }
}
