//! The syntax tree. Every node knows the line it came from.

/// A key a game can listen for. Letters are lower-case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    Space,
    Letter(char),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub line: usize,
    pub kind: ExprKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Num(f64),
    Text(String),
    Bool(bool),
    Name(String),
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Neg(Box<Expr>),
    Compare {
        op: CompareOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Logic {
        op: LogicOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Not(Box<Expr>),
    Ask(Box<Expr>),
    Random {
        from: Box<Expr>,
        to: Box<Expr>,
    },
    RandomItem(Box<Expr>),
    Round(Box<Expr>),
    Item {
        index: Box<Expr>,
        list: Box<Expr>,
    },
    Length(Box<Expr>),
    ListLit(Vec<Expr>),
    CallExpr {
        name: String,
        args: Vec<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareOp {
    Is,
    IsNot,
    More,
    Less,
    AtLeast,
    AtMost,
    Contains,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicOp {
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Branch {
    pub cond: Expr,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub line: usize,
    pub kind: StmtKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    Assign {
        name: String,
        value: Expr,
    },
    Print(Expr),
    AskStmt(Expr),
    If {
        branches: Vec<Branch>,
        else_body: Option<Vec<Stmt>>,
    },
    RepeatTimes {
        count: Expr,
        body: Vec<Stmt>,
    },
    RepeatUntil {
        cond: Expr,
        body: Vec<Stmt>,
    },
    ForRange {
        name: String,
        from: Expr,
        to: Expr,
        body: Vec<Stmt>,
    },
    ForList {
        name: String,
        list: Expr,
        body: Vec<Stmt>,
    },
    ListAdd {
        value: Expr,
        list: Expr,
    },
    ListRemove {
        value: Expr,
        list: Expr,
    },
    Define {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    CallStmt {
        name: String,
        args: Vec<Expr>,
        missing_with: bool,
    },
    GiveBack(Expr),
    Stop,
    Wait(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub body: Vec<Stmt>,
}
