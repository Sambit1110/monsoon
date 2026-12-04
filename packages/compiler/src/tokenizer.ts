import { findHabit } from './habits.js'
import { CompileError, KEYWORDS, type Token } from './tokens.js'

const QUOTES = new Set(['"', '“', '”'])
const SYMBOLS = new Set(['+', '-', '*', '/', '(', ')', ',', '='])
const WORD_START = /[\p{L}]/u
const WORD_PART = /[\p{L}\p{N}_\p{M}]/u
const DIGIT = /[0-9]/
// Characters you can't see: zero-width spaces, joiners, control characters.
const HIDDEN = /[\p{Cf}\p{Cc}\p{Zl}\p{Zp}]/u

const fail = (line: number, message: string, tryInstead?: string): never => {
  throw new CompileError(tryInstead === undefined ? { line, message } : { line, message, tryInstead })
}

interface Level {
  width: number
  char: string
}

export function tokenize(source: string): Token[] {
  const tokens: Token[] = []
  const levels: Level[] = [{ width: 0, char: '' }]
  // Files saved with a byte order mark, and code pasted with non-breaking spaces, read like plain text.
  const lines = source.replace(/^\uFEFF/, '').replace(/\p{Zs}/gu, ' ').split(/\r?\n/)

  lines.forEach((text, index) => {
    const line = index + 1
    const indent = /^[ \t]*/.exec(text)![0]
    const rest = text.slice(indent.length)
    if (rest.trim() === '' || rest.startsWith('#')) return

    const habit = findHabit(withoutNote(text), line)
    if (habit) throw new CompileError(habit)

    checkIndent(indent, line, levels, tokens)
    tokenizeLine(rest, line, tokens)
    tokens.push({ kind: 'newline', value: '', line })
  })

  const last = lines.length
  while (levels.length > 1) {
    levels.pop()
    tokens.push({ kind: 'dedent', value: '', line: last })
  }
  tokens.push({ kind: 'eof', value: '', line: last })
  return tokens
}

/** The line without its note, so a note can hold anything. */
function withoutNote(text: string): string {
  let quoted = false
  let i = 0
  for (const c of text) {
    if (QUOTES.has(c)) quoted = !quoted
    else if (c === '#' && !quoted) return text.slice(0, i)
    i += c.length
  }
  return text
}

function checkIndent(indent: string, line: number, levels: Level[], tokens: Token[]) {
  const mixedMessage = 'This line mixes tabs and spaces at the start. Indent with only spaces or only tabs.'
  if (indent.includes(' ') && indent.includes('\t')) fail(line, mixedMessage)
  const char = indent[0] ?? ''
  const top = levels[levels.length - 1]

  if (indent.length > top.width) {
    if (top.width > 0 && char !== top.char) fail(line, mixedMessage)
    levels.push({ width: indent.length, char })
    tokens.push({ kind: 'indent', value: '', line })
    return
  }
  while (indent.length < levels[levels.length - 1].width) {
    levels.pop()
    tokens.push({ kind: 'dedent', value: '', line })
  }
  const now = levels[levels.length - 1]
  if (indent.length !== now.width) {
    fail(line, "This line doesn't line up with any line above it. Move it so it lines up with the block it belongs to.")
  }
  if (now.width > 0 && char !== now.char) fail(line, mixedMessage)
}

function tokenizeLine(text: string, line: number, tokens: Token[]) {
  const chars = Array.from(text)
  let i = 0
  while (i < chars.length) {
    const c = chars[i]
    if (c === ' ' || c === '\t') {
      i++
    } else if (c === '#') {
      return
    } else if (QUOTES.has(c)) {
      let j = i + 1
      while (j < chars.length && !QUOTES.has(chars[j])) j++
      if (j >= chars.length) {
        fail(line, 'This text has no closing ". Add " at the end of the text.', `${text.trim()}"`)
      }
      tokens.push({ kind: 'text', value: chars.slice(i + 1, j).join(''), line })
      i = j + 1
    } else if (DIGIT.test(c)) {
      let j = i
      while (j < chars.length && DIGIT.test(chars[j])) j++
      if (chars[j] === '.' && DIGIT.test(chars[j + 1] ?? '')) {
        j++
        while (j < chars.length && DIGIT.test(chars[j])) j++
      }
      tokens.push({ kind: 'number', value: chars.slice(i, j).join(''), line })
      i = j
    } else if (WORD_START.test(c)) {
      let j = i
      while (j < chars.length && WORD_PART.test(chars[j])) j++
      const value = chars.slice(i, j).join('').toLowerCase()
      tokens.push({ kind: KEYWORDS.has(value) ? 'word' : 'name', value, line })
      i = j
    } else if (SYMBOLS.has(c)) {
      tokens.push({ kind: 'symbol', value: c, line })
      i++
    } else {
      if (HIDDEN.test(c)) {
        fail(line, "This line has a hidden character that Monsoon doesn't use. It often comes from copying code from a website. Delete it, or type the line again.")
      }
      fail(line, `Monsoon doesn't use the symbol \`${c}\`.`)
    }
  }
}
