import type { Branch, CompareOp, Expr, Program, Stmt } from './ast.js'
import { OTHER_ELSE_WORDS, elseLine } from './else-words.js'
import { tokenize } from './tokenizer.js'
import { CompileError, GAME_WORDS, type Token } from './tokens.js'

/** Turn Monsoon source into a syntax tree. Hand-written recursive descent. */
export function parse(source: string): Program {
  return new Parser(tokenize(source), source.split(/\r\n|\r|\n/)).program()
}

const fail = (line: number, message: string, tryInstead?: string): never => {
  throw new CompileError(tryInstead === undefined ? { line, message } : { line, message, tryInstead })
}

class Parser {
  private pos = 0

  constructor(
    private tokens: Token[],
    private lines: string[],
  ) {}

  // ---- token helpers ----

  private peek(ahead = 0): Token {
    return this.tokens[Math.min(this.pos + ahead, this.tokens.length - 1)]
  }

  private next(): Token {
    const t = this.peek()
    if (this.pos < this.tokens.length - 1) this.pos++
    return t
  }

  private isWord(value: string, ahead = 0): boolean {
    const t = this.peek(ahead)
    return t.kind === 'word' && t.value === value
  }

  private isSymbol(value: string, ahead = 0): boolean {
    const t = this.peek(ahead)
    return t.kind === 'symbol' && t.value === value
  }

  private atLineEnd(): boolean {
    const k = this.peek().kind
    return k === 'newline' || k === 'eof' || k === 'dedent'
  }

  private eatWord(value: string): boolean {
    if (!this.isWord(value)) return false
    this.next()
    return true
  }

  private notUnderstood(t: Token = this.peek()): never {
    if (t.kind === 'newline' || t.kind === 'eof' || t.kind === 'dedent') {
      const before = this.tokens[this.tokens.indexOf(t) - 1]
      return fail(t.line, `This line stopped too early. Something is missing after \`${before?.value ?? ''}\`.`)
    }
    if (t.kind === 'indent') {
      return fail(t.line, "This line is indented, but the line above doesn't start a block. Remove the spaces at the start.")
    }
    if (t.kind === 'word' && GAME_WORDS.has(t.value)) return this.gameWord(t)
    return fail(t.line, `I didn't understand \`${t.kind === 'text' ? `"${t.value}"` : t.value}\` here.`)
  }

  private gameWord(t: Token): never {
    return fail(t.line, `\`${t.value}\` is a game word. Games are coming in a later version of Monsoon.`)
  }

  private keywordAsName(t: Token): never {
    return fail(t.line, `\`${t.value}\` is a Monsoon word, so it can't be used as a name. Try another name, like \`my_${t.value}\`.`)
  }

  /** A name the student is making (a value name, loop name, word or input). */
  private newName(onMissing: () => never): string {
    const t = this.peek()
    if (t.kind === 'name') return this.next().value
    if (t.kind === 'word' && !GAME_WORDS.has(t.value) && !['from', 'in', 'with'].includes(t.value)) this.keywordAsName(t)
    return onMissing()
  }

  private endOfLine() {
    if (this.peek().kind === 'newline') {
      this.next()
      return
    }
    if (this.peek().kind === 'eof' || this.peek().kind === 'dedent') return
    this.notUnderstood()
  }

  // ---- statements ----

  program(): Program {
    const body = this.statements(0)
    if (this.peek().kind !== 'eof') this.notUnderstood()
    return { body }
  }

  private statements(depth: number): Stmt[] {
    const body: Stmt[] = []
    while (this.peek().kind !== 'eof' && this.peek().kind !== 'dedent') {
      body.push(this.statement(depth))
    }
    return body
  }

  /** The indented lines under a block line such as `if`. */
  private block(keyword: string, depth: number, line: number): Stmt[] {
    this.endOfLine()
    if (this.peek().kind !== 'indent') {
      fail(line, `The lines that belong to this \`${keyword}\` need to be indented under it.`, '    print "Hello"')
    }
    this.next()
    const body = this.statements(depth + 1)
    if (this.peek().kind === 'dedent') this.next()
    return body
  }

  private statement(depth: number): Stmt {
    const t = this.peek()
    const line = t.line

    if (t.kind === 'indent') this.notUnderstood(t)
    if (t.kind === 'word' && this.isSymbol('=', 1)) this.keywordAsName(t)

    if (t.kind === 'name') return this.nameStatement(depth)
    if (t.kind !== 'word') this.notUnderstood(t)
    if (GAME_WORDS.has(t.value)) this.gameWord(t)

    let stmt: Stmt
    switch (t.value) {
      case 'print':
        this.next()
        stmt = { type: 'Show', value: this.expr(), line }
        break
      case 'ask':
        this.next()
        stmt = { type: 'AskStmt', prompt: this.additive(), line }
        break
      case 'if':
        return this.ifStatement(depth)
      case 'else':
        return fail(line, '`else` needs an `if` just above it, at the same indentation.')
      case 'repeat':
        return this.repeat(depth)
      case 'for':
        return this.forEach(depth)
      case 'add': {
        this.next()
        const value = this.expr()
        if (!this.eatWord('to')) this.notUnderstood()
        stmt = { type: 'ListAdd', value, list: this.expr(), line }
        break
      }
      case 'remove': {
        this.next()
        const value = this.expr()
        if (!this.eatWord('from')) this.notUnderstood()
        stmt = { type: 'ListRemove', value, list: this.expr(), line }
        break
      }
      case 'to':
        return this.define(depth)
      case 'give':
        this.next()
        if (!this.eatWord('back')) this.notUnderstood()
        stmt = { type: 'GiveBack', value: this.expr(), line }
        break
      case 'stop':
        this.next()
        stmt = { type: 'Stop', line }
        break
      case 'wait': {
        this.next()
        const seconds = this.expr()
        if (!this.eatWord('seconds') && !this.eatWord('second')) this.notUnderstood()
        stmt = { type: 'Wait', seconds, line }
        break
      }
      default:
        return this.notUnderstood(t)
    }
    this.endOfLine()
    return stmt
  }

  /** `otherwise`, `elif`, `elsif`: point to `else` or `else if`, keeping the rest of the line. */
  private otherElse(t: Token): never {
    const fixed = elseLine(this.lines[t.line - 1] ?? '')
    return fail(t.line, `\`${t.value}\` isn't a Monsoon word. Did you mean \`${fixed.word}\`?`, fixed.line)
  }

  private nameStatement(_depth: number): Stmt {
    const t = this.next()
    const line = t.line
    let stmt: Stmt
    if (OTHER_ELSE_WORDS.has(t.value.toLowerCase()) && !this.isSymbol('=')) this.otherElse(t)
    if (this.isSymbol('=')) {
      this.next()
      if (this.atLineEnd()) fail(line, `\`${t.value} =\` needs a value after the =.`, `${t.value} = 0`)
      stmt = { type: 'Assign', name: t.value, value: this.expr(), line }
    } else if (this.eatWord('with')) {
      stmt = { type: 'CallStmt', name: t.value, args: this.commaList(), line }
    } else if (this.atLineEnd()) {
      stmt = { type: 'CallStmt', name: t.value, args: [], line }
    } else {
      // `shw "hi"` or `greet "Asha"`: parse it as a call so the checker can explain.
      stmt = { type: 'CallStmt', name: t.value, args: this.commaList(), missingWith: true, line }
    }
    this.endOfLine()
    return stmt
  }

  private ifStatement(depth: number): Stmt {
    const line = this.next().line
    const branches: Branch[] = []
    if (this.atLineEnd()) fail(line, "You started an `if` but didn't say what to check.", 'if age is more than 18')
    branches.push({ cond: this.expr(), body: this.block('if', depth, line) })
    let otherwise: Stmt[] | undefined
    while (this.isWord('else')) {
      const oLine = this.next().line
      if (this.eatWord('if')) {
        if (this.atLineEnd()) fail(oLine, "You started an `if` but didn't say what to check.", 'else if age is more than 18')
        branches.push({ cond: this.expr(), body: this.block('else if', depth, oLine) })
      } else {
        otherwise = this.block('else', depth, oLine)
        break
      }
    }
    return otherwise ? { type: 'If', branches, otherwise, line } : { type: 'If', branches, line }
  }

  private repeat(depth: number): Stmt {
    const line = this.next().line
    const needHow = () => fail(line, '`repeat` needs to know how many times or until when.', 'repeat 3 times')
    if (this.eatWord('until')) {
      if (this.atLineEnd()) {
        fail(line, "You started a `repeat until` but didn't say what to wait for.", 'repeat until guess is secret')
      }
      const cond = this.expr()
      return { type: 'RepeatUntil', cond, body: this.block('repeat until', depth, line), line }
    }
    if (this.atLineEnd()) needHow()
    const count = this.expr()
    if (!this.eatWord('times')) needHow()
    return { type: 'RepeatTimes', count, body: this.block('repeat', depth, line), line }
  }

  private forEach(depth: number): Stmt {
    const line = this.next().line
    const needWhat = (): never =>
      fail(line, '`for each` needs a name and what to go through.', 'for each n from 1 to 10')
    if (!this.eatWord('each')) needWhat()
    const name = this.newName(needWhat)
    if (this.eatWord('from')) {
      const from = this.expr()
      if (!this.eatWord('to')) needWhat()
      const to = this.expr()
      return { type: 'ForRange', name, from, to, body: this.block('for each', depth, line), line }
    }
    if (this.eatWord('in')) {
      const list = this.expr()
      return { type: 'ForList', name, list, body: this.block('for each', depth, line), line }
    }
    return needWhat()
  }

  private define(depth: number): Stmt {
    const t = this.next()
    const line = t.line
    if (depth > 0) fail(line, 'Make new words with `to` at the start of a line, not inside another block.')
    const name = this.newName(() => this.notUnderstood())
    const params: string[] = []
    if (this.eatWord('with')) {
      params.push(this.newName(() => this.notUnderstood()))
      while (this.isSymbol(',')) {
        this.next()
        params.push(this.newName(() => this.notUnderstood()))
      }
    }
    return { type: 'Define', name, params, body: this.block('to', depth, line), line }
  }

  private commaList(): Expr[] {
    const items = [this.expr()]
    while (this.isSymbol(',')) {
      this.next()
      items.push(this.expr())
    }
    return items
  }

  // ---- expressions ----

  expr(): Expr {
    return this.or()
  }

  private or(): Expr {
    let left = this.and()
    while (this.isWord('or')) {
      const line = this.next().line
      left = { type: 'Logic', op: 'or', left, right: this.and(), line }
    }
    return left
  }

  private and(): Expr {
    let left = this.not()
    while (this.isWord('and')) {
      const line = this.next().line
      left = { type: 'Logic', op: 'and', left, right: this.not(), line }
    }
    return left
  }

  private not(): Expr {
    if (this.isWord('not')) {
      const line = this.next().line
      return { type: 'Not', value: this.not(), line }
    }
    return this.comparison()
  }

  private comparison(): Expr {
    const left = this.additive()
    const line = this.peek().line
    let op: CompareOp | null = null
    if (this.eatWord('contains')) {
      op = 'contains'
    } else if (this.eatWord('is')) {
      if (this.eatWord('not')) op = 'isNot'
      else if (this.eatWord('more')) op = this.than('more')
      else if (this.eatWord('less')) op = this.than('less')
      else if (this.eatWord('at')) {
        if (this.eatWord('least')) op = 'atLeast'
        else if (this.eatWord('most')) op = 'atMost'
        else this.notUnderstood()
      } else op = 'is'
    }
    if (op === null) return left
    return { type: 'Compare', op, left, right: this.additive(), line }
  }

  private than<T extends CompareOp>(op: T): T {
    if (!this.eatWord('than')) this.notUnderstood()
    return op
  }

  private additive(): Expr {
    let left = this.multiplicative()
    while (this.isSymbol('+') || this.isSymbol('-')) {
      const t = this.next()
      left = { type: 'Binary', op: t.value as '+' | '-', left, right: this.multiplicative(), line: t.line }
    }
    return left
  }

  private multiplicative(): Expr {
    let left = this.unary()
    while (this.isSymbol('*') || this.isSymbol('/')) {
      const t = this.next()
      left = { type: 'Binary', op: t.value as '*' | '/', left, right: this.unary(), line: t.line }
    }
    return left
  }

  private unary(): Expr {
    if (this.isSymbol('-')) {
      const line = this.next().line
      return { type: 'Neg', value: this.unary(), line }
    }
    return this.primary()
  }

  private primary(): Expr {
    const t = this.peek()
    const line = t.line
    switch (t.kind) {
      case 'number':
        this.next()
        return { type: 'Num', value: Number(t.value), line }
      case 'text':
        this.next()
        return { type: 'Text', value: t.value, line }
      case 'name':
        this.next()
        if (this.eatWord('with')) return { type: 'CallExpr', name: t.value, args: this.commaList(), line }
        return { type: 'Name', name: t.value, line }
      case 'symbol':
        if (t.value === '(') {
          this.next()
          const inner = this.expr()
          if (!this.isSymbol(')')) this.notUnderstood()
          this.next()
          return inner
        }
        return this.notUnderstood(t)
      case 'word':
        return this.wordExpr(t)
      default:
        return this.notUnderstood(t)
    }
  }

  private wordExpr(t: Token): Expr {
    const line = t.line
    if (GAME_WORDS.has(t.value)) this.gameWord(t)
    switch (t.value) {
      case 'yes':
      case 'no':
        this.next()
        return { type: 'Bool', value: t.value === 'yes', line }
      case 'ask':
        this.next()
        return { type: 'Ask', prompt: this.additive(), line }
      case 'random': {
        this.next()
        if (this.eatWord('item')) {
          if (!this.eatWord('of')) this.notUnderstood()
          return { type: 'RandomItem', list: this.primary(), line }
        }
        const from = this.additive()
        if (!this.eatWord('to')) this.notUnderstood()
        return { type: 'Random', from, to: this.additive(), line }
      }
      case 'round':
        this.next()
        return { type: 'Round', value: this.primary(), line }
      case 'item': {
        this.next()
        const index = this.additive()
        if (!this.eatWord('of')) this.notUnderstood()
        return { type: 'Item', index, list: this.additive(), line }
      }
      case 'length':
        this.next()
        if (!this.eatWord('of')) this.notUnderstood()
        return { type: 'Length', value: this.primary(), line }
      case 'list':
        this.next()
        if (this.atLineEnd() || this.isSymbol(')')) return { type: 'ListLit', items: [], line }
        return { type: 'ListLit', items: this.commaList(), line }
      default:
        return this.notUnderstood(t)
    }
  }
}
