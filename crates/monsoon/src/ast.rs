//! The syntax tree. Every node knows the line it came from.

use crate::engine::ShapeKind;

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

/// The keys `moves with` listens to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySet {
    Arrows,
    Wasd,
}

/// What a `Behave` line gives a thing.
#[derive(Debug, Clone, PartialEq)]
pub enum BehaviourSyntax {
    MovesWith(KeySet),
    Chases(Expr),
    Follows(Expr),
    Wanders,
    Stops,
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
    /// `choose "Yes", "No"`: shows the choices in a box and gives back the one picked.
    Choose(Vec<Expr>),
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
    /// `circle`, `square` or `text`, with the options the student gave.
    Shape {
        shape: ShapeKind,
        colour: Option<String>,
        size: Option<Box<Expr>>,
        at: Option<(Box<Expr>, Box<Expr>)>,
        text: Option<Box<Expr>>,
        /// Fixed to the screen instead of the world.
        on_screen: bool,
    },
    /// `picture knight` or `picture "hero.png"`, with the options the student gave.
    Picture {
        source: AssetSource,
        size: Option<Box<Expr>>,
        at: Option<(Box<Expr>, Box<Expr>)>,
        /// Fixed to the screen instead of the world.
        on_screen: bool,
    },
    /// `that coin`: the thing of that group a `when` block is about.
    That(String),
    /// `x of ball`, `colour of ball`, ...
    Prop {
        prop: Prop,
        thing: Box<Expr>,
    },
}

/// Where a picture or sound comes from: a built-in name, or a file named in quotes.
#[derive(Debug, Clone, PartialEq)]
pub enum AssetSource {
    BuiltIn(String),
    File(String),
}

/// A property of a shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prop {
    X,
    Y,
    Size,
    Colour,
    Text,
    Picture,
    Speed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Left,
    Right,
    Up,
    Down,
}

/// What starts an event block.
#[derive(Debug, Clone, PartialEq)]
pub enum EventTrigger {
    Key(Key),
    Touches { thing: String, other: EventOther },
    Clicked(String),
    /// `when hero enters cave`: the subject and the area name.
    Enters { thing: String, area: String },
    /// `when hero talks to old_man`: the subject and the one talked to.
    TalksTo { thing: String, other: String },
    Every(f64),
    Forever,
}

/// What a shape can touch in `when a touches ...`.
#[derive(Debug, Clone, PartialEq)]
pub enum EventOther {
    Thing(String),
    Edge,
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
    Move {
        thing: Expr,
        dir: Dir,
        amount: Expr,
    },
    MoveTo {
        thing: Expr,
        x: Expr,
        y: Expr,
    },
    SetProp {
        prop: Prop,
        thing: Expr,
        value: Expr,
    },
    /// `hero moves with arrow keys`, `slime chases hero`, `old_man wanders`, `slime stops`.
    Behave {
        thing: Expr,
        behaviour: BehaviourSyntax,
    },
    Background(Expr),
    /// `camera follows hero`.
    CameraFollows(Expr),
    /// `ground grass` or `ground "sand.png"`: the picture tiled under the whole world.
    Ground(AssetSource),
    /// `go to cave`: the area name.
    GoTo(String),
    /// `say "Hello"`: shows the value in the speech box and waits until it is closed.
    Say(Expr),
    PlaySound(AssetSource),
    PlayMusic(AssetSource),
    StopMusic,
    /// A picture on a line of its own, like `picture key at 3, 3`: made, but not named.
    PictureLine(Expr),
    RemoveThing(Expr),
    /// `add coin at 7, 2`: a new member of a legend group.
    AddToGroup {
        group: String,
        x: Expr,
        y: Expr,
    },
    Event {
        trigger: EventTrigger,
        body: Vec<Stmt>,
    },
}

/// The rows of a `world` or `area` map: the line it is on, its name (`None` for `world`), and
/// each row with its own line.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldMap {
    pub line: usize,
    pub name: Option<String>,
    pub rows: Vec<(usize, String)>,
}

/// A legend line like `T is tree, solid`.
#[derive(Debug, Clone, PartialEq)]
pub struct Legend {
    pub line: usize,
    pub ch: char,
    pub name: String,
    pub solid: bool,
    pub picture: Option<AssetSource>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub body: Vec<Stmt>,
    /// The `world` (one map) or the `area` maps, in written order.
    pub maps: Vec<WorldMap>,
    pub legend: Vec<Legend>,
}
