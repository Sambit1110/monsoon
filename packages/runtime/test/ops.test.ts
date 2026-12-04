import { describe, expect, test } from 'vitest'
import { MonsoonRuntimeError, createRuntime, type MonsoonError } from '@monsoon/runtime'

const rt = createRuntime(() => {})

function errorOf(fn: () => unknown): MonsoonError {
  try {
    fn()
  } catch (e) {
    if (e instanceof MonsoonRuntimeError) return e.detail
    throw e
  }
  throw new Error('expected a MonsoonRuntimeError')
}

describe('maths and text', () => {
  test('+ adds numbers and joins text', () => {
    expect(rt.add('Score: ', 5, 1)).toBe('Score: 5')
    expect(rt.add(2, 3, 1)).toBe(5)
  })
  test('dividing by zero is R1', () => {
    expect(errorOf(() => rt.div(1, 0, 3))).toEqual({ line: 3, message: "You can't divide by zero." })
  })
  test('maths on text is R4', () => {
    expect(errorOf(() => rt.sub('a', 1, 2))).toEqual({ line: 2, message: '`-` only works with numbers.' })
  })
  test('+ with a list is R12', () => {
    expect(errorOf(() => rt.add(rt.list('a'), 1, 2)).message).toBe("`+` can't join a list. To put something in a list, use `add`.")
  })
})

describe('comparing', () => {
  test('text compares ignoring capitals and edge spaces', () => {
    expect(rt.is(' paris', 'Paris')).toBe(true)
    expect(rt.is(5, '5')).toBe(false)
    expect(rt.isNot(1, 2)).toBe(true)
    expect(rt.contains('Hello', 'ELL', 1)).toBe(true)
    expect(rt.contains(rt.list('Red', 'Blue'), 'red', 1)).toBe(true)
  })
  test('more than needs numbers (R5)', () => {
    expect(errorOf(() => rt.more('a', 1, 4))).toEqual({ line: 4, message: '`is more than` only works with numbers.' })
    expect(rt.atLeast(3, 3, 1)).toBe(true)
    expect(rt.less(2, 3, 1)).toBe(true)
  })
  test('a check must be yes or no (R3)', () => {
    expect(errorOf(() => rt.yesNo(5, 'if', 2))).toEqual({ line: 2, message: '`if` needs a check that is yes or no, like `score is 5`.' })
    expect(rt.yesNo(true, 'if', 2)).toBe(true)
  })
})

describe('lists', () => {
  test('items start at 1', () => {
    expect(rt.item(rt.list('a'), 1, 1, 'x')).toBe('a')
  })
  test('a missing item is R2', () => {
    expect(errorOf(() => rt.item(rt.list('red', 'green'), 5, 7, 'colours'))).toEqual({
      line: 7,
      message: '`colours` has 2 items, so there is no item 5.',
    })
    expect(errorOf(() => rt.item(rt.list('red'), 2, 7, 'colours')).message).toBe('`colours` has 1 item, so there is no item 2.')
  })
  test('removing something that is not there is R11', () => {
    expect(errorOf(() => rt.listRemove('blue', rt.list('red'), 2, 'colours'))).toEqual({
      line: 2,
      message: '`colours` doesn\'t have "blue" in it, so it can\'t be removed.',
    })
  })
  test('add needs a list (R13)', () => {
    expect(errorOf(() => rt.listAdd(1, 5, 2, 'score'))).toEqual({ line: 2, message: "`add … to` needs a list, but `score` isn't one." })
  })
  test('add, remove, length', () => {
    const l = rt.list('a')
    rt.listAdd('b', l, 1, 'l')
    rt.listRemove('A', l, 1, 'l')
    expect(l.items).toEqual(['b'])
    expect(rt.length(l, 1)).toBe(1)
    // text length counts the letters a reader sees, not code points
    expect(rt.length('नमस्ते', 1)).toBe(3)
    expect(rt.length('🌧️', 1)).toBe(1)
    expect(rt.length('Asha', 1)).toBe(4)
  })
})

describe('loops and random', () => {
  test('range counts up or down', () => {
    expect([...rt.range(3, 1, 1)]).toEqual([3, 2, 1])
    expect([...rt.range(1, 3, 1)]).toEqual([1, 2, 3])
  })
  test('range needs whole numbers (R16)', () => {
    expect(errorOf(() => [...rt.range(1.5, 3, 1)]).message).toBe('`for each … from` needs whole numbers, like `for each n from 1 to 10`.')
  })
  test('repeat needs a whole number (R6)', () => {
    expect(errorOf(() => rt.times(-1, 1)).message).toBe('`repeat` needs a whole number of times, like `repeat 3 times`.')
    expect(rt.times(3, 1)).toBe(3)
  })
  test('random uses the given source', () => {
    expect(createRuntime(() => {}, { random: () => 0 }).random(1, 10, 1)).toBe(1)
    expect(createRuntime(() => {}, { random: () => 0.999999 }).random(1, 10, 1)).toBe(10)
    expect(createRuntime(() => {}, { random: () => 0 }).randomItem(rt.list('x', 'y'), 1, 'l')).toBe('x')
  })
  test('random needs whole numbers (R10)', () => {
    expect(errorOf(() => rt.random(1.5, 3, 1)).message).toBe('`random` needs two whole numbers, like `random 1 to 10`.')
  })
})

describe('show, ask, wait, values', () => {
  test('show formats the value', () => {
    const shown: string[] = []
    createRuntime((t) => shown.push(t)).show(0.1 + 0.2)
    expect(shown).toEqual(['0.3'])
  })
  test('ask and wait make requests', () => {
    expect(rt.ask('Name?')).toEqual({ kind: 'ask', prompt: 'Name?' })
    expect(rt.wait(0.5, 1)).toEqual({ kind: 'wait', ms: 500 })
    expect(errorOf(() => rt.wait('x', 1)).message).toBe('`wait` needs a number of seconds, like `wait 1 second`.')
  })
  test('a name with no value is C2', () => {
    expect(errorOf(() => rt.need(undefined, 'score', 9))).toEqual({
      line: 9,
      message: "`score` doesn't have a value yet. Give it one first, like `score = 0`.",
      tryInstead: 'score = 0',
    })
    expect(rt.need(3, 'score', 9)).toBe(3)
  })
  test('a word that gives nothing back is R15', () => {
    expect(errorOf(() => rt.result(undefined, 'greet', 4)).message).toBe("`greet` doesn't give back a value, so it can't be used here.")
  })
  test('round and the current line', () => {
    expect(rt.round(2.6, 1)).toBe(3)
    rt.at(12)
    expect(rt.currentLine).toBe(12)
  })
})

describe('numbers that show the same are the same', () => {
  test('comparisons use the number as it is shown', () => {
    expect(rt.is(0.1 + 0.2, 0.3)).toBe(true)
    expect(rt.isNot(0.1 + 0.2, 0.3)).toBe(false)
    expect(rt.more(0.1 + 0.2, 0.3, 1)).toBe(false)
    expect(rt.atMost(0.1 + 0.2, 0.3, 1)).toBe(true)
    expect(rt.contains(rt.list(0.3), 0.1 + 0.2, 1)).toBe(true)
  })
  test('a number that shows as whole counts as whole', () => {
    expect(rt.times((0.1 + 0.2) * 10, 1)).toBe(3)
    expect(rt.item(rt.list('a', 'b', 'c'), (0.1 + 0.2) * 10, 1)).toBe('c')
    expect([...rt.range(1, (0.1 + 0.2) * 10, 1)]).toEqual([1, 2, 3])
  })
})

describe('numbers that get too big', () => {
  const tooBig = { line: 4, message: 'This number got too big for Monsoon to work with.' }
  test('maths that goes past the biggest number is an error, not Infinity', () => {
    expect(errorOf(() => rt.mul(1e300, 1e300, 4))).toEqual(tooBig)
    expect(errorOf(() => rt.add(1.7e308, 1.7e308, 4))).toEqual(tooBig)
    expect(errorOf(() => rt.sub(-1.7e308, 1.7e308, 4))).toEqual(tooBig)
    expect(errorOf(() => rt.div(1e300, 1e-300, 4))).toEqual(tooBig)
  })
})
