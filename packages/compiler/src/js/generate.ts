import type { Expr, Stmt } from '../ast.js'
import type { Backend } from '../backend.js'
import { assignedNames, type CheckedProgram } from '../checker.js'

/**
 * Generates the body of a generator function `function* ($rt) { … }`.
 * Monsoon names become `v_<name>` and words become `f_<name>`, so no Monsoon
 * name can clash with a JavaScript keyword. Any character outside a-z, 0-9 and _ is
 * written as `$<hex>$`, so names like `area²` or `नाम` are always valid JavaScript.
 */
export const jsBackend: Backend = {
  name: 'javascript',
  generate(program: CheckedProgram): string {
    return new JsGenerator(program).program()
  },
}

const safe = (name: string) => name.replace(/[^a-z0-9_]/gu, (c) => `\$${c.codePointAt(0)!.toString(16)}\$`)
const v = (name: string) => `v_${safe(name)}`
const f = (name: string) => `f_${safe(name)}`
const str = (s: string) => JSON.stringify(s)
const label = (e: Expr) => str(e.type === 'Name' ? e.name : 'the list')
const TURN = "if ($rt.tick()) yield { kind: 'turn' };"

class JsGenerator {
  private out: string[] = []
  private depth = 0
  private loops = 0

  constructor(private checked: CheckedProgram) {}

  program(): string {
    const globals = [...this.checked.globals]
    if (globals.length) this.emit(`let ${globals.map(v).join(', ')};`)
    for (const s of this.checked.body) if (s.type === 'Define') this.define(s)
    this.statements(this.checked.body.filter((s) => s.type !== 'Define'))
    return this.out.join('\n')
  }

  private emit(line: string) {
    this.out.push('  '.repeat(this.depth) + line)
  }

  private block(open: string, body: () => void, close = '}') {
    this.emit(open)
    this.depth++
    body()
    this.depth--
    this.emit(close)
  }

  private define(s: Extract<Stmt, { type: 'Define' }>) {
    const locals = [...assignedNames(s.body)].filter((n) => !this.checked.globals.has(n) && !s.params.includes(n))
    this.block(`function* ${f(s.name)}(${s.params.map(v).join(', ')}) {`, () => {
      if (locals.length) this.emit(`let ${locals.map(v).join(', ')};`)
      this.statements(s.body)
    })
  }

  private statements(body: Stmt[]) {
    for (const s of body) this.statement(s)
  }

  private loopBody(body: Stmt[]) {
    this.statements(body)
    this.emit(TURN)
  }

  private statement(s: Stmt) {
    const at = `$rt.at(${s.line});`
    switch (s.type) {
      case 'Assign':
        this.emit(`${at} ${v(s.name)} = ${this.expr(s.value)};`)
        return
      case 'Show':
        this.emit(`${at} $rt.show(${this.expr(s.value)});`)
        return
      case 'AskStmt':
        this.emit(`${at} yield $rt.ask(${this.expr(s.prompt)});`)
        return
      case 'If': {
        this.emit(at)
        s.branches.forEach((b, i) => {
          const cond = `$rt.yesNo(${this.expr(b.cond)}, "if", ${b.cond.line})`
          const head = i === 0 ? `if (${cond}) {` : `} else if (${cond}) {`
          this.emit(head)
          this.depth++
          this.statements(b.body)
          this.depth--
        })
        if (s.otherwise) {
          this.emit('} else {')
          this.depth++
          this.statements(s.otherwise)
          this.depth--
        }
        this.emit('}')
        return
      }
      case 'RepeatTimes': {
        const i = `i${this.loops++}`
        this.emit(at)
        this.block(`for (let ${i} = $rt.times(${this.expr(s.count)}, ${s.line}); ${i} > 0; ${i}--) {`, () => this.loopBody(s.body))
        return
      }
      case 'RepeatUntil':
        this.emit(at)
        this.block(`while (!$rt.yesNo(${this.expr(s.cond)}, "repeat until", ${s.line})) {`, () => this.loopBody(s.body))
        return
      case 'ForRange':
        this.emit(at)
        this.block(`for (${v(s.name)} of $rt.range(${this.expr(s.from)}, ${this.expr(s.to)}, ${s.line})) {`, () =>
          this.loopBody(s.body),
        )
        return
      case 'ForList':
        this.emit(at)
        this.block(`for (${v(s.name)} of $rt.iter(${this.expr(s.list)}, ${s.line}, ${label(s.list)})) {`, () =>
          this.loopBody(s.body),
        )
        return
      case 'ListAdd':
        this.emit(`${at} $rt.listAdd(${this.expr(s.value)}, ${this.expr(s.list)}, ${s.line}, ${label(s.list)});`)
        return
      case 'ListRemove':
        this.emit(`${at} $rt.listRemove(${this.expr(s.value)}, ${this.expr(s.list)}, ${s.line}, ${label(s.list)});`)
        return
      case 'CallStmt':
        this.emit(`${at} yield* ${f(s.name)}(${s.args.map((a) => this.expr(a)).join(', ')});`)
        return
      case 'GiveBack':
        this.emit(`${at} return ${this.expr(s.value)};`)
        return
      case 'Stop':
        this.emit(`${at} $rt.stop();`)
        return
      case 'Wait':
        this.emit(`${at} yield $rt.wait(${this.expr(s.seconds)}, ${s.line});`)
        return
      case 'Define':
        return
    }
  }

  private expr(e: Expr): string {
    const L = e.line
    switch (e.type) {
      case 'Num':
        return String(e.value)
      case 'Text':
        return str(e.value)
      case 'Bool':
        return String(e.value)
      case 'Name':
        return `$rt.need(${v(e.name)}, ${str(e.name)}, ${L})`
      case 'Binary': {
        const op = { '+': 'add', '-': 'sub', '*': 'mul', '/': 'div' }[e.op]
        return `$rt.${op}(${this.expr(e.left)}, ${this.expr(e.right)}, ${L})`
      }
      case 'Neg':
        return `$rt.neg(${this.expr(e.value)}, ${L})`
      case 'Compare':
        if (e.op === 'is' || e.op === 'isNot') return `$rt.${e.op}(${this.expr(e.left)}, ${this.expr(e.right)})`
        return `$rt.${e.op}(${this.expr(e.left)}, ${this.expr(e.right)}, ${L})`
      case 'Logic': {
        const js = e.op === 'and' ? '&&' : '||'
        return `($rt.yesNo(${this.expr(e.left)}, "${e.op}", ${L}) ${js} $rt.yesNo(${this.expr(e.right)}, "${e.op}", ${L}))`
      }
      case 'Not':
        return `!$rt.yesNo(${this.expr(e.value)}, "not", ${L})`
      case 'Ask':
        return `(yield $rt.ask(${this.expr(e.prompt)}))`
      case 'Random':
        return `$rt.random(${this.expr(e.from)}, ${this.expr(e.to)}, ${L})`
      case 'RandomItem':
        return `$rt.randomItem(${this.expr(e.list)}, ${L}, ${label(e.list)})`
      case 'Round':
        return `$rt.round(${this.expr(e.value)}, ${L})`
      case 'Item':
        return `$rt.item(${this.expr(e.list)}, ${this.expr(e.index)}, ${L}, ${label(e.list)})`
      case 'Length':
        return `$rt.length(${this.expr(e.value)}, ${L})`
      case 'ListLit':
        return `$rt.list(${e.items.map((i) => this.expr(i)).join(', ')})`
      case 'CallExpr':
        return `$rt.result((yield* ${f(e.name)}(${e.args.map((a) => this.expr(a)).join(', ')})), ${str(e.name)}, ${L})`
    }
  }
}
