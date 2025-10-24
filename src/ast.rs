use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Lit {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    None,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinOp {
    Or,
    And,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    In,
    NotIn,
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Concat, // ~
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnOp {
    Not,
    Neg,
    Plus,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Lit(Lit),
    Name(String),
    Attr(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Slice {
        value: Box<Expr>,
        start: Option<Box<Expr>>,
        end: Option<Box<Expr>>,
        step: Option<Box<Expr>>,
    },
    Call {
        func: Box<Expr>,
        args: Vec<Expr>,
        kwargs: Vec<(String, Expr)>,
    },
    Filter {
        expr: Box<Expr>,
        name: String,
        args: Vec<Expr>,
        kwargs: Vec<(String, Expr)>,
    },
    Test {
        expr: Box<Expr>,
        name: String,
        args: Vec<Expr>,
        kwargs: Vec<(String, Expr)>,
    },
    BinOp(Box<Expr>, BinOp, Box<Expr>),
    UnOp(UnOp, Box<Expr>),
    Conditional {
        then_expr: Box<Expr>,
        cond: Box<Expr>,
        else_expr: Box<Expr>,
    },
    List(Vec<Expr>),
    Tuple(Vec<Expr>),
    Dict(Vec<(Expr, Expr)>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum LoopTarget {
    Name(String),
    Tuple(Vec<LoopTarget>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Template {
    pub nodes: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Text(String),
    Output(Expr),

    If {
        cond: Expr,
        body: Vec<Node>,
        elifs: Vec<(Expr, Vec<Node>)>,
        else_body: Option<Vec<Node>>,
    },
    For {
        target: LoopTarget,
        iter: Expr,
        body: Vec<Node>,
        else_body: Option<Vec<Node>>,
        recursive: bool,
    },

    With {
        assignments: Vec<(String, Expr)>,
        body: Vec<Node>,
    },

    Set {
        targets: Vec<LoopTarget>,
        value: Expr,
        block_body: Option<Vec<Node>>,
    },

    Do {
        expr: Expr,
    },

    FilterBlock {
        name: String,
        args: Vec<Expr>,
        kwargs: Vec<(String, Expr)>,
        body: Vec<Node>,
    },

    Block {
        name: String,
        body: Vec<Node>,
        scoped: bool,
    },

    Extends {
        parent: Expr,
    },

    Include {
        template: Expr,
        ignore_missing: bool,
        with_context: bool,
    },

    Import {
        template: Expr,
        as_name: String,
    },

    FromImport {
        template: Expr,
        names: Vec<(String, Option<String>)>,
        with_context: bool,
    },

    Macro {
        name: String,
        params: Vec<String>,
        kwargs: Vec<(String, Expr)>, // default values
        body: Vec<Node>,
        caller: bool, // True when used with call blocks
    },

    Call {
        macro_expr: Expr, // expression resolving to macro
        args: Vec<Expr>,
        kwargs: Vec<(String, Expr)>,
        body: Vec<Node>, // caller() content
    },

    Raw(String),
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
