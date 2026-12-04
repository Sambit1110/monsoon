import { MonsoonRuntimeError } from './errors.js'
import { MonsoonList, formatValue, type Value } from './values.js'

export interface RuntimeOptions {
  /** Source of randomness, 0 ≤ n < 1. Tests pass a fixed one. */
  random?: () => number
  /** How long generated code may run before giving the host a turn. */
  sliceMs?: number
}

export type Request = { kind: 'ask'; prompt: string } | { kind: 'wait'; ms: number } | { kind: 'turn' }

/** Thrown by `stop`; the scheduler treats it as a normal finish. */
export const STOP: unique symbol = Symbol('monsoon.stop')

type Any = Value | undefined

const fail = (line: number, message: string, tryInstead?: string): never => {
  throw new MonsoonRuntimeError(tryInstead === undefined ? { line, message } : { line, message, tryInstead })
}

const isNumber = (v: Any): v is number => typeof v === 'number'
const isText = (v: Any): v is string => typeof v === 'string'
const isList = (v: Any): v is MonsoonList => v instanceof MonsoonList
const isWhole = (v: Any): v is number => isNumber(v) && Number.isInteger(v)
const plain = (s: string) => s.trim().toLowerCase()

/** How a list is named in a message: its name in backticks, or "This list". */
const named = (label: string | undefined) => (label && label !== 'the list' ? `\`${label}\`` : 'This list')
const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? '' : 's'}`
const quoted = (v: Value) => (isText(v) ? `"${v}"` : formatValue(v))

function same(a: Any, b: Any): boolean {
  if (isText(a) && isText(b)) return plain(a) === plain(b)
  if (isList(a) && isList(b)) return a.items.length === b.items.length && a.items.every((x, i) => same(x, b.items[i]))
  return a === b
}

/** The `$rt` object generated code talks to. */
// Splits text into the letters a reader sees, so "नमस्ते" has 3 and "🌧️" has 1.
const letters = new Intl.Segmenter(undefined, { granularity: 'grapheme' })

export function createRuntime(show: (text: string) => void, options: RuntimeOptions = {}) {
  const random = options.random ?? Math.random
  const sliceMs = options.sliceMs ?? 10
  let currentLine = 0
  let lastTurn = Date.now()

  const numbers = (op: string, a: Any, b: Any, line: number): [number, number] => {
    if (!isNumber(a) || !isNumber(b)) fail(line, `\`${op}\` only works with numbers.`)
    return [a as number, b as number]
  }
  const compare = (cmp: string, a: Any, b: Any, line: number): [number, number] => {
    if (!isNumber(a) || !isNumber(b)) fail(line, `\`${cmp}\` only works with numbers.`)
    return [a as number, b as number]
  }
  const needList = (op: string, v: Any, line: number, label?: string): MonsoonList => {
    if (!isList(v)) {
      const who = label && label !== 'the list' ? `\`${label}\`` : 'this'
      fail(line, `\`${op}\` needs a list, but ${who} isn't one.`)
    }
    return v as MonsoonList
  }

  return {
    get currentLine() {
      return currentLine
    },
    at(line: number) {
      currentLine = line
    },
    need<T>(v: T | undefined, name: string, line: number): T {
      if (v === undefined) fail(line, `\`${name}\` doesn't have a value yet. Give it one first, like \`${name} = 0\`.`, `${name} = 0`)
      return v as T
    },

    add(a: Any, b: Any, line: number): Value {
      if (isList(a) || isList(b)) fail(line, "`+` can't join a list. To put something in a list, use `add`.")
      if (isNumber(a) && isNumber(b)) return a + b
      if (isText(a) || isText(b)) return formatValue(a as Value) + formatValue(b as Value)
      return fail(line, '`+` only works with numbers.')
    },
    sub(a: Any, b: Any, line: number) {
      const [x, y] = numbers('-', a, b, line)
      return x - y
    },
    mul(a: Any, b: Any, line: number) {
      const [x, y] = numbers('*', a, b, line)
      return x * y
    },
    div(a: Any, b: Any, line: number) {
      const [x, y] = numbers('/', a, b, line)
      if (y === 0) fail(line, "You can't divide by zero.")
      return x / y
    },
    neg(a: Any, line: number) {
      if (!isNumber(a)) fail(line, '`-` only works with numbers.')
      return -(a as number)
    },

    is: (a: Any, b: Any) => same(a, b),
    isNot: (a: Any, b: Any) => !same(a, b),
    more: (a: Any, b: Any, line: number) => {
      const [x, y] = compare('is more than', a, b, line)
      return x > y
    },
    less: (a: Any, b: Any, line: number) => {
      const [x, y] = compare('is less than', a, b, line)
      return x < y
    },
    atLeast: (a: Any, b: Any, line: number) => {
      const [x, y] = compare('is at least', a, b, line)
      return x >= y
    },
    atMost: (a: Any, b: Any, line: number) => {
      const [x, y] = compare('is at most', a, b, line)
      return x <= y
    },
    contains(a: Any, b: Any, line: number): boolean {
      if (isList(a)) return a.items.some((x) => same(x, b))
      if (isText(a)) return plain(a).includes(plain(formatValue(b as Value)))
      return fail(line, '`contains` only works with text and lists.')
    },
    yesNo(v: Any, kw: string, line: number): boolean {
      if (typeof v !== 'boolean') fail(line, `\`${kw}\` needs a check that is yes or no, like \`score is 5\`.`)
      return v as boolean
    },

    list: (...items: Value[]) => new MonsoonList(items),
    item(list: Any, i: Any, line: number, label?: string): Value {
      const l = needList('item … of', list, line, label)
      if (!isWhole(i) || i < 1 || i > l.items.length) {
        fail(line, `${named(label)} has ${plural(l.items.length, 'item')}, so there is no item ${formatValue(i as Value)}.`)
      }
      return l.items[(i as number) - 1]
    },
    length(v: Any, line: number): number {
      if (isList(v)) return v.items.length
      if (isText(v)) return Array.from(letters.segment(v)).length
      return fail(line, '`length of` only works with text and lists.')
    },
    listAdd(v: Value, list: Any, line: number, label?: string) {
      needList('add … to', list, line, label).items.push(v)
    },
    listRemove(v: Value, list: Any, line: number, label?: string) {
      const l = needList('remove … from', list, line, label)
      const index = l.items.findIndex((x) => same(x, v))
      if (index < 0) fail(line, `${named(label)} doesn't have ${quoted(v)} in it, so it can't be removed.`)
      l.items.splice(index, 1)
    },
    iter(list: Any, line: number, label?: string): Value[] {
      return needList('for each … in', list, line, label).items.slice()
    },

    random(a: Any, b: Any, line: number): number {
      if (!isWhole(a) || !isWhole(b)) fail(line, '`random` needs two whole numbers, like `random 1 to 10`.')
      const lo = Math.min(a as number, b as number)
      const hi = Math.max(a as number, b as number)
      return lo + Math.floor(random() * (hi - lo + 1))
    },
    randomItem(list: Any, line: number, label?: string): Value {
      const l = needList('random item of', list, line, label)
      if (l.items.length === 0) fail(line, `${named(label)} has 0 items, so there is no item 1.`)
      return l.items[Math.floor(random() * l.items.length)]
    },
    round(v: Any, line: number): number {
      if (!isNumber(v)) fail(line, '`round` only works with numbers.')
      return Math.round(v as number)
    },

    times(n: Any, line: number): number {
      if (!isWhole(n) || n < 0) fail(line, '`repeat` needs a whole number of times, like `repeat 3 times`.')
      return n as number
    },
    *range(from: Any, to: Any, line: number): Generator<number> {
      if (!isWhole(from) || !isWhole(to)) fail(line, '`for each … from` needs whole numbers, like `for each n from 1 to 10`.')
      const step = (to as number) >= (from as number) ? 1 : -1
      for (let n = from as number; step > 0 ? n <= (to as number) : n >= (to as number); n += step) yield n
    },

    show(v: Value) {
      show(formatValue(v))
    },
    ask(prompt: Value): Request {
      return { kind: 'ask', prompt: formatValue(prompt) }
    },
    wait(seconds: Any, line: number): Request {
      if (!isNumber(seconds) || seconds < 0) fail(line, '`wait` needs a number of seconds, like `wait 1 second`.')
      return { kind: 'wait', ms: (seconds as number) * 1000 }
    },
    tick(): boolean {
      const now = Date.now()
      if (now - lastTurn <= sliceMs) return false
      lastTurn = now
      return true
    },
    turned() {
      lastTurn = Date.now()
    },
    result(v: Any, name: string, line: number): Value {
      if (v === undefined) fail(line, `\`${name}\` doesn't give back a value, so it can't be used here.`)
      return v as Value
    },
    stop(): never {
      throw STOP
    },
  }
}

export type Rt = ReturnType<typeof createRuntime>
