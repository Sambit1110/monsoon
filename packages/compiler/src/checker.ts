import type { Expr, Program, Stmt } from './ast.js'
import { closestWord } from './suggest.js'
import { CompileError, KEYWORDS } from './tokens.js'

export interface WordInfo {
  params: string[]
  line: number
}

export interface CheckedProgram extends Program {
  words: Map<string, WordInfo>
  globals: Set<string>
}

// Words a suggestion may offer, by where the mistake is. Game words and colours are left out until they can be used.
const STATEMENT_WORDS = ['print', 'ask', 'if', 'else', 'repeat', 'for', 'add', 'remove', 'give', 'stop', 'wait', 'to']
const VALUE_WORDS = ['ask', 'not', 'list', 'item', 'length', 'random', 'round', 'yes', 'no']
// Words other languages use to put text on the screen.
const PRINT_FAMILY: ReadonlySet<string> = new Set(['show', 'say', 'echo', 'puts', 'display'])
type Place = 'statement' | 'value'

interface Scope {
  known: Set<string>
  /** Every name assigned anywhere in this scope (to tell C2 from C1). */
  assigned: Set<string>
  inWord: boolean
}

const fail = (line: number, message: string, tryInstead?: string): never => {
  throw new CompileError(tryInstead === undefined ? { line, message } : { line, message, tryInstead })
}

/** Names assigned directly in these statements (not inside `to` blocks). */
export function assignedNames(body: Stmt[], into = new Set<string>()): Set<string> {
  for (const s of body) {
    switch (s.type) {
      case 'Assign':
        into.add(s.name)
        break
      case 'ForRange':
      case 'ForList':
        into.add(s.name)
        assignedNames(s.body, into)
        break
      case 'If':
        for (const b of s.branches) assignedNames(b.body, into)
        if (s.otherwise) assignedNames(s.otherwise, into)
        break
      case 'RepeatTimes':
      case 'RepeatUntil':
        assignedNames(s.body, into)
        break
    }
  }
  return into
}

/** Check a program for mistakes the student can fix before running it. */
export function check(program: Program, source = ''): CheckedProgram {
  return new Checker(program, source.split(/\r?\n/)).run()
}

class Checker {
  private words = new Map<string, WordInfo>()
  private globals: Set<string>

  constructor(
    private program: Program,
    private lines: string[],
  ) {
    this.globals = assignedNames(program.body)
  }

  run(): CheckedProgram {
    for (const s of this.program.body) {
      if (s.type !== 'Define') continue
      const earlier = this.words.get(s.name)
      if (earlier) {
        fail(s.line, `You already made a word called \`${s.name}\` on line ${earlier.line}. Give this one a different name.`)
      }
      this.words.set(s.name, { params: s.params, line: s.line })
    }
    const top: Scope = { known: new Set(), assigned: this.globals, inWord: false }
    this.statements(this.program.body, top)
    return { ...this.program, words: this.words, globals: this.globals }
  }

  private statements(body: Stmt[], scope: Scope) {
    for (const s of body) this.statement(s, scope)
  }

  private statement(s: Stmt, scope: Scope) {
    switch (s.type) {
      case 'Assign':
        this.expr(s.value, scope)
        if (this.words.has(s.name)) {
          fail(s.line, `\`${s.name}\` is a word you made with \`to\`, so it can't also hold a value.`)
        }
        scope.known.add(s.name)
        break
      case 'Show':
        this.expr(s.value, scope)
        break
      case 'AskStmt':
        this.expr(s.prompt, scope)
        break
      case 'If':
        for (const b of s.branches) {
          this.expr(b.cond, scope)
          this.statements(b.body, scope)
        }
        if (s.otherwise) this.statements(s.otherwise, scope)
        break
      case 'RepeatTimes':
        this.expr(s.count, scope)
        this.statements(s.body, scope)
        break
      case 'RepeatUntil':
        this.expr(s.cond, scope)
        this.statements(s.body, scope)
        break
      case 'ForRange':
        this.expr(s.from, scope)
        this.expr(s.to, scope)
        scope.known.add(s.name)
        this.statements(s.body, scope)
        break
      case 'ForList':
        this.expr(s.list, scope)
        scope.known.add(s.name)
        this.statements(s.body, scope)
        break
      case 'ListAdd':
      case 'ListRemove':
        this.expr(s.value, scope)
        this.expr(s.list, scope)
        break
      case 'Define': {
        const locals = assignedNames(s.body)
        const known = new Set([...this.globals, ...s.params])
        const assigned = new Set([...this.globals, ...s.params, ...locals])
        this.statements(s.body, { known, assigned, inWord: true })
        break
      }
      case 'CallStmt':
        if (!this.words.has(s.name) && (scope.known.has(s.name) || scope.assigned.has(s.name))) {
          fail(s.line, `\`${s.name}\` is a name, not a word you can run. To see what's in it, use \`print\`.`, `print ${s.name}`)
        }
        this.call(s.name, s.args, s.line, scope, s.missingWith === true, 'statement')
        break
      case 'GiveBack':
        if (!scope.inWord) fail(s.line, '`give back` only works inside a `to` block.')
        this.expr(s.value, scope)
        break
      case 'Wait':
        this.expr(s.seconds, scope)
        break
      case 'Stop':
        break
    }
  }

  private call(name: string, args: Expr[], line: number, scope: Scope, missingWith = false, place: Place = 'value') {
    const word = this.words.get(name)
    if (!word) return this.unknown(name, line, scope, place)
    if (missingWith) {
      fail(line, `To give \`${name}\` its inputs, use \`with\`.`, this.lineWith(line, name, `${name} with`))
    }
    if (args.length !== word.params.length) {
      const k = word.params.length
      const message =
        k === 0
          ? `\`${name}\` doesn't need any inputs, but got ${args.length}.`
          : `\`${name}\` needs ${k} ${k === 1 ? 'input' : 'inputs'} (${word.params.join(', ')}), but got ${args.length}.`
      fail(line, message)
    }
    for (const a of args) this.expr(a, scope)
  }

  private unknown(name: string, line: number, scope: Scope, place: Place): never {
    if (scope.assigned.has(name)) {
      return fail(line, `\`${name}\` doesn't have a value yet. Give it one first, like \`${name} = 0\`.`, `${name} = 0`)
    }
    const candidates =
      place === 'statement' ? [...STATEMENT_WORDS, ...this.words.keys()] : [...VALUE_WORDS, ...this.words.keys(), ...scope.known]
    const suggestion = place === 'statement' && PRINT_FAMILY.has(name) ? 'print' : closestWord(name, candidates)
    if (suggestion) {
      return fail(line, `\`${name}\` isn't a Monsoon word. Did you mean \`${suggestion}\`?`, this.lineWith(line, name, suggestion))
    }
    return fail(line, `\`${name}\` isn't a Monsoon word or a name you've made yet.`)
  }

  /** The student's line with one word swapped, for a `Try:` suggestion. */
  private lineWith(line: number, from: string, to: string): string | undefined {
    const text = this.lines[line - 1]
    if (text === undefined) return undefined
    const escaped = from.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    return text.trim().replace(new RegExp(`(?<![\\p{L}\\p{N}_])${escaped}(?![\\p{L}\\p{N}_])`, 'iu'), to)
  }

  private expr(e: Expr, scope: Scope) {
    switch (e.type) {
      case 'Num':
      case 'Text':
      case 'Bool':
        return
      case 'Name':
        if (this.words.has(e.name)) {
          const word = this.words.get(e.name)!
          if (word.params.length > 0) this.call(e.name, [], e.line, scope)
          Object.assign(e, { type: 'CallExpr', args: [] })
          return
        }
        if (!scope.known.has(e.name)) this.unknown(e.name, e.line, scope, 'value')
        return
      case 'Binary':
      case 'Compare':
      case 'Logic':
        this.expr(e.left, scope)
        this.expr(e.right, scope)
        return
      case 'Neg':
      case 'Not':
      case 'Round':
      case 'Length':
        this.expr(e.value, scope)
        return
      case 'Ask':
        this.expr(e.prompt, scope)
        return
      case 'Random':
        this.expr(e.from, scope)
        this.expr(e.to, scope)
        return
      case 'RandomItem':
        this.expr(e.list, scope)
        return
      case 'Item':
        this.expr(e.index, scope)
        this.expr(e.list, scope)
        return
      case 'ListLit':
        for (const item of e.items) this.expr(item, scope)
        return
      case 'CallExpr':
        this.call(e.name, e.args, e.line, scope)
        return
    }
  }
}
