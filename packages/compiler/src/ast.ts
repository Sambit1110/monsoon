/** The syntax tree. Every node knows the line it came from. */

interface Node {
  line: number
}

export type Expr =
  | (Node & { type: 'Num'; value: number })
  | (Node & { type: 'Text'; value: string })
  | (Node & { type: 'Bool'; value: boolean })
  | (Node & { type: 'Name'; name: string })
  | (Node & { type: 'Binary'; op: '+' | '-' | '*' | '/'; left: Expr; right: Expr })
  | (Node & { type: 'Neg'; value: Expr })
  | (Node & { type: 'Compare'; op: CompareOp; left: Expr; right: Expr })
  | (Node & { type: 'Logic'; op: 'and' | 'or'; left: Expr; right: Expr })
  | (Node & { type: 'Not'; value: Expr })
  | (Node & { type: 'Ask'; prompt: Expr })
  | (Node & { type: 'Random'; from: Expr; to: Expr })
  | (Node & { type: 'RandomItem'; list: Expr })
  | (Node & { type: 'Round'; value: Expr })
  | (Node & { type: 'Item'; index: Expr; list: Expr })
  | (Node & { type: 'Length'; value: Expr })
  | (Node & { type: 'ListLit'; items: Expr[] })
  | (Node & { type: 'CallExpr'; name: string; args: Expr[] })

export type CompareOp = 'is' | 'isNot' | 'more' | 'less' | 'atLeast' | 'atMost' | 'contains'

export interface Branch {
  cond: Expr
  body: Stmt[]
}

export type Stmt =
  | (Node & { type: 'Assign'; name: string; value: Expr })
  | (Node & { type: 'Show'; value: Expr })
  | (Node & { type: 'AskStmt'; prompt: Expr })
  | (Node & { type: 'If'; branches: Branch[]; otherwise?: Stmt[] })
  | (Node & { type: 'RepeatTimes'; count: Expr; body: Stmt[] })
  | (Node & { type: 'RepeatUntil'; cond: Expr; body: Stmt[] })
  | (Node & { type: 'ForRange'; name: string; from: Expr; to: Expr; body: Stmt[] })
  | (Node & { type: 'ForList'; name: string; list: Expr; body: Stmt[] })
  | (Node & { type: 'ListAdd'; value: Expr; list: Expr })
  | (Node & { type: 'ListRemove'; value: Expr; list: Expr })
  | (Node & { type: 'Define'; name: string; params: string[]; body: Stmt[] })
  | (Node & { type: 'CallStmt'; name: string; args: Expr[]; missingWith?: boolean })
  | (Node & { type: 'GiveBack'; value: Expr })
  | (Node & { type: 'Stop' })
  | (Node & { type: 'Wait'; seconds: Expr })

export interface Program {
  body: Stmt[]
}

export type StmtOf<T extends Stmt['type']> = Extract<Stmt, { type: T }>
export type ExprOf<T extends Expr['type']> = Extract<Expr, { type: T }>
