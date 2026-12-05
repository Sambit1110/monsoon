import { describe, expect, test } from 'vitest'
import { CompileError, KEYWORDS, check, closestWord, parse } from '@monsoon/compiler'

const checkSource = (source: string) => check(parse(source), source)

function errorOf(source: string) {
  try {
    checkSource(source)
  } catch (e) {
    if (e instanceof CompileError) return e.detail
    throw e
  }
  throw new Error('expected a CompileError')
}

describe('print and other languages', () => {
  test('words from other languages point to print', () => {
    for (const w of ['show', 'say', 'echo', 'puts', 'display']) {
      expect(errorOf(`${w} "hi"`)).toEqual({ line: 1, message: `\`${w}\` isn't a Monsoon word. Did you mean \`print\`?`, tryInstead: 'print "hi"' })
    }
  })
  test('prnt is close to print', () => {
    expect(errorOf('prnt "hi"')).toEqual({ line: 1, message: "`prnt` isn't a Monsoon word. Did you mean `print`?", tryInstead: 'print "hi"' })
  })
  test('a word called show can still be made and used', () => {
    expect(() => checkSource('to show\n    print 1\nshow')).not.toThrow()
  })
})

describe('closestWord', () => {
  test('finds a near word', () => {
    expect(closestWord('prnt', KEYWORDS)).toBe('print')
    expect(closestWord('repaet', KEYWORDS)).toBe('repeat')
  })
  test('gives up on far words', () => {
    expect(closestWord('zzzzz', KEYWORDS)).toBeNull()
  })
})

describe('check', () => {
  test('C1 with a suggestion', () => {
    expect(errorOf('pirnt "hi"')).toEqual({ line: 1, message: "`pirnt` isn't a Monsoon word. Did you mean `print`?", tryInstead: 'print "hi"' })
  })

  test('suggestions only offer words that fit where the mistake is', () => {
    // a statement never starts with a colour, and a value is never `or`
    expect(errorOf('prnt "hi"')).toEqual({ line: 1, message: "`prnt` isn't a Monsoon word. Did you mean `print`?", tryInstead: 'print "hi"' })
    expect(errorOf('print colr')).toEqual({ line: 1, message: "`colr` isn't a Monsoon word or a name you've made yet." })
    expect(errorOf('colour = "red"\nprint colr')).toEqual({
      line: 2,
      message: "`colr` isn't a Monsoon word. Did you mean `colour`?",
      tryInstead: 'print colour',
    })
    expect(errorOf('x = rondom')).toEqual({ line: 1, message: "`rondom` isn't a Monsoon word. Did you mean `random`?", tryInstead: 'x = random' })
  })

  test('C1 without a suggestion', () => {
    expect(errorOf('blorp')).toEqual({ line: 1, message: "`blorp` isn't a Monsoon word or a name you've made yet." })
  })

  test('C2 a name used before it has a value', () => {
    expect(errorOf('print score\nscore = 1')).toEqual({
      line: 1,
      message: "`score` doesn't have a value yet. Give it one first, like `score = 0`.",
      tryInstead: 'score = 0',
    })
  })

  test('a name on its own line is not a word you can run', () => {
    const expected = {
      line: 2,
      message: "`score` is a name, not a word you can run. To see what's in it, use `print`.",
      tryInstead: 'print score',
    }
    expect(errorOf('score = 5\nscore')).toEqual(expected)
    expect(errorOf('score = 5\nscore 6')).toEqual(expected)
  })

  test('C3 wrong number of inputs', () => {
    expect(errorOf('to plus with a, b\n    give back a + b\nprint plus with 1')).toEqual({
      line: 3,
      message: '`plus` needs 2 inputs (a, b), but got 1.',
    })
    expect(errorOf('to twice with n\n    give back n * 2\nprint twice with 1, 2')).toEqual({
      line: 3,
      message: '`twice` needs 1 input (n), but got 2.',
    })
  })

  test('C4 give back outside a word', () => {
    expect(errorOf('give back 1')).toEqual({ line: 1, message: '`give back` only works inside a `to` block.' })
  })

  test('C5 the same word twice', () => {
    expect(errorOf('to greet\n    print 1\nto greet\n    print 2')).toEqual({
      line: 3,
      message: 'You already made a word called `greet` on line 1. Give this one a different name.',
    })
  })

  test('C6 a word used as a value name', () => {
    expect(errorOf('to greet\n    print 1\ngreet = 3')).toEqual({
      line: 3,
      message: "`greet` is a word you made with `to`, so it can't also hold a value.",
    })
  })

  test('words can be used before their to line', () => {
    expect(() => checkSource('greet\nto greet\n    print 1')).not.toThrow()
  })

  test('inside a word, top-level names made later are fine', () => {
    expect(() => checkSource('to f\n    print score\nscore = 1\nf')).not.toThrow()
  })

  test('a bare word name becomes a call', () => {
    const program = checkSource('to roll\n    give back 4\nx = roll')
    expect(program.body[1]).toMatchObject({ type: 'Assign', value: { type: 'CallExpr', name: 'roll', args: [] } })
    expect(program.words.get('roll')).toEqual({ params: [], line: 1 })
    expect(program.globals.has('x')).toBe(true)
  })

  test('a word given inputs without with', () => {
    expect(errorOf('to greet with name\n    print name\ngreet "Asha"')).toEqual({
      line: 3,
      message: 'To give `greet` its inputs, use `with`.',
      tryInstead: 'greet with "Asha"',
    })
  })
})
