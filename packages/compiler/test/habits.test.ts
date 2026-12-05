import { describe, expect, test } from 'vitest'
import { CompileError, findHabit, tokenize } from '@monsoon/compiler'

const H2 = 'Monsoon uses words instead of symbols.'
const H3 = 'To compare, use `is`.'
const H4 = 'Monsoon changes a value with `=` and `+`.'

const habit = (line: string) => findHabit(line, 7)

describe('findHabit', () => {
  test('print with brackets is not a habit any more', () => {
    expect(habit('print("hi")')).toBeNull()
    expect(habit('print "hi"')).toBeNull()
    expect(habit('print = 5')).toBeNull()
  })

  test('habit Try lines turn elif and otherwise into else', () => {
    expect(findHabit('elif x > 1:', 3)).toEqual({ line: 3, message: 'Monsoon uses words instead of symbols.', tryInstead: 'else if x is more than 1' })
    expect(findHabit('elif x == 1', 3)).toEqual({ line: 3, message: 'To compare, use `is`.', tryInstead: 'else if x is 1' })
    expect(findHabit('else if x = 1', 3)).toEqual({ line: 3, message: 'To compare, use `is`.', tryInstead: 'else if x is 1' })
    expect(findHabit('else:', 3)).toEqual({ line: 3, message: "Monsoon doesn't need a colon at the end of a line.", tryInstead: 'else' })
    expect(findHabit('otherwise:', 3)).toEqual({ line: 3, message: "Monsoon doesn't need a colon at the end of a line.", tryInstead: 'else' })
  })

  test('comparison symbols are H2', () => {
    expect(habit('if x > 5:')).toEqual({ line: 7, message: H2, tryInstead: 'if x is more than 5' })
    expect(habit('if x <= 5')).toEqual({ line: 7, message: H2, tryInstead: 'if x is at most 5' })
    expect(habit('if a != b')).toEqual({ line: 7, message: H2, tryInstead: 'if a is not b' })
  })

  test('= or == in a check is H3', () => {
    expect(habit('if score = 5')).toEqual({ line: 7, message: H3, tryInstead: 'if score is 5' })
    expect(habit('if score == 5:')).toEqual({ line: 7, message: H3, tryInstead: 'if score is 5' })
    expect(habit('repeat until a == b')).toEqual({ line: 7, message: H3, tryInstead: 'repeat until a is b' })
  })

  test('++ and += are H4', () => {
    expect(habit('score++')).toEqual({ line: 7, message: H4, tryInstead: 'score = score + 1' })
    expect(habit('score += 10')).toEqual({ line: 7, message: H4, tryInstead: 'score = score + 10' })
    expect(habit('lives -= 1')).toEqual({ line: 7, message: H4, tryInstead: 'lives = lives - 1' })
  })

  test('list[0] is H5', () => {
    expect(habit('print colours[0]')).toEqual({
      line: 7,
      message: 'Lists start at 1 in Monsoon.',
      tryInstead: 'print item 1 of colours',
    })
  })

  test('a colon at the end is H6', () => {
    expect(habit('repeat 3 times:')).toEqual({
      line: 7,
      message: "Monsoon doesn't need a colon at the end of a line.",
      tryInstead: 'repeat 3 times',
    })
  })

  test('a semicolon is H7', () => {
    expect(habit('print 1;')).toEqual({
      line: 7,
      message: "Monsoon doesn't need `;` at the end of a line.",
      tryInstead: 'print 1',
    })
  })

  test('braces are H8', () => {
    expect(habit('if yes {')).toEqual({
      line: 7,
      message: 'Monsoon uses indentation instead of { and }. Indent the lines that belong to a block.',
    })
  })

  test('symbols inside text are ignored', () => {
    expect(habit('print "a > b; [0]"')).toBeNull()
  })

  test('a normal assignment is not a habit', () => {
    expect(habit('x = 1')).toBeNull()
  })

  test('tokenize reports habits on the right line', () => {
    try {
      tokenize('x = 1\nif x > 5:')
      throw new Error('expected a CompileError')
    } catch (e) {
      expect(e).toBeInstanceOf(CompileError)
      expect((e as CompileError).detail).toEqual({ line: 2, message: H2, tryInstead: 'if x is more than 5' })
    }
  })
})
