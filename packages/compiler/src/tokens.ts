import type { MonsoonError } from '@monsoon/runtime'

export type TokenKind = 'word' | 'name' | 'number' | 'text' | 'symbol' | 'newline' | 'indent' | 'dedent' | 'eof'

export interface Token {
  kind: TokenKind
  value: string
  line: number
}

/** Thrown while compiling. */
export class CompileError extends Error {
  constructor(public detail: MonsoonError) {
    super(detail.message)
    this.name = 'CompileError'
  }
}

export const COLOURS: ReadonlySet<string> = new Set([
  'red', 'orange', 'yellow', 'green', 'blue', 'purple', 'pink', 'brown', 'black', 'white', 'grey',
])

export const GAME_WORDS: ReadonlySet<string> = new Set([
  'circle', 'square', 'text', 'size', 'background', 'move', 'left', 'right', 'up', 'down',
  'hide', 'when', 'key', 'touches', 'edge', 'clicked', 'every', 'forever',
])

/** Every Monsoon word (spec 5.10). None of them can be used as a name. */
export const KEYWORDS: ReadonlySet<string> = new Set([
  'show', 'ask',
  'if', 'otherwise',
  'is', 'not', 'more', 'less', 'than', 'at', 'least', 'most', 'contains', 'and', 'or',
  'repeat', 'times', 'until', 'for', 'each', 'from', 'to', 'in',
  'list', 'add', 'remove', 'item', 'of', 'length', 'random', 'round',
  'with', 'give', 'back',
  'yes', 'no',
  'stop', 'wait', 'second', 'seconds',
  ...GAME_WORDS,
  ...COLOURS,
])
