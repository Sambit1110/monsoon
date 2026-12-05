import { describe, expect, test } from 'vitest'
import { CompileError, compile, parse } from '@monsoon/compiler'

const first = (source: string) => parse(source).body[0]

function errorOf(source: string) {
  try {
    parse(source)
  } catch (e) {
    if (e instanceof CompileError) return e.detail
    throw e
  }
  throw new Error('expected a CompileError')
}

describe('parse: expressions', () => {
  test('maths order', () => {
    expect(first('x = 1 + 2 * 3')).toMatchObject({
      type: 'Assign',
      name: 'x',
      value: { type: 'Binary', op: '+', left: { type: 'Num', value: 1 }, right: { type: 'Binary', op: '*' } },
    })
  })

  test('comparisons, and, not', () => {
    expect(first('if a is more than 5 and not b\n    print 1')).toMatchObject({
      type: 'If',
      branches: [{ cond: { type: 'Logic', op: 'and', left: { type: 'Compare', op: 'more' }, right: { type: 'Not' } } }],
    })
  })

  test('every comparison word', () => {
    const op = (src: string) => (first(`x = a ${src} b`) as any).value.op
    expect(op('is')).toBe('is')
    expect(op('is not')).toBe('isNot')
    expect(op('is less than')).toBe('less')
    expect(op('is at least')).toBe('atLeast')
    expect(op('is at most')).toBe('atMost')
    expect(op('contains')).toBe('contains')
  })

  test('negative numbers and brackets', () => {
    expect(first('x = -(1 + 2)')).toMatchObject({ value: { type: 'Neg', value: { type: 'Binary', op: '+' } } })
  })
})

describe('parse: statements', () => {
  test('if / else if / else', () => {
    const node = first('if a\n    print 1\nelse if b\n    print 2\nelse\n    print 3') as any
    expect(node.type).toBe('If')
    expect(node.branches).toHaveLength(2)
    expect(node.otherwise).toHaveLength(1)
  })

  test('the four loops', () => {
    expect(first('repeat 3 times\n    print 1')).toMatchObject({ type: 'RepeatTimes', count: { value: 3 } })
    expect(first('repeat until g is s\n    print 1')).toMatchObject({ type: 'RepeatUntil', cond: { type: 'Compare' } })
    expect(first('for each n from 1 to 10\n    print n')).toMatchObject({ type: 'ForRange', name: 'n' })
    expect(first('for each c in colours\n    print c')).toMatchObject({ type: 'ForList', name: 'c', list: { name: 'colours' } })
  })

  test('lists', () => {
    expect(first('colours = list "red", "green"')).toMatchObject({ value: { type: 'ListLit', items: [{}, {}] } })
    expect(first('empty = list')).toMatchObject({ value: { type: 'ListLit', items: [] } })
    expect(first('add "blue" to colours')).toMatchObject({ type: 'ListAdd', value: { value: 'blue' }, list: { name: 'colours' } })
    expect(first('remove "red" from colours')).toMatchObject({ type: 'ListRemove', value: { value: 'red' } })
    expect(first('print item 1 of colours')).toMatchObject({ value: { type: 'Item', index: { value: 1 }, list: { name: 'colours' } } })
    expect(first('print length of colours')).toMatchObject({ value: { type: 'Length' } })
    expect(first('print random item of colours')).toMatchObject({ value: { type: 'RandomItem' } })
    expect(first('print random 1 to 10')).toMatchObject({ value: { type: 'Random', from: { value: 1 }, to: { value: 10 } } })
    expect(first('print round x')).toMatchObject({ value: { type: 'Round', value: { type: 'Name', name: 'x' } } })
  })

  test('making and using words', () => {
    const body = parse('to plus with a, b\n    give back a + b\ntotal = plus with 3, 4').body
    expect(body[0]).toMatchObject({ type: 'Define', name: 'plus', params: ['a', 'b'], body: [{ type: 'GiveBack' }] })
    expect(body[1]).toMatchObject({ type: 'Assign', value: { type: 'CallExpr', name: 'plus', args: [{}, {}] } })
    expect(first('greet')).toMatchObject({ type: 'CallStmt', name: 'greet', args: [] })
    expect(first('greet with "Asha"')).toMatchObject({ type: 'CallStmt', name: 'greet', args: [{ value: 'Asha' }] })
  })

  test('ask, wait, stop', () => {
    expect(first('name = ask "Name?"')).toMatchObject({ value: { type: 'Ask', prompt: { value: 'Name?' } } })
    expect(first('ask "Press enter"')).toMatchObject({ type: 'AskStmt' })
    expect(first('wait 0.5 seconds')).toMatchObject({ type: 'Wait', seconds: { value: 0.5 } })
    expect(first('wait 1 second')).toMatchObject({ type: 'Wait' })
    expect(first('stop')).toMatchObject({ type: 'Stop' })
  })

  test('nodes carry their line', () => {
    expect(parse('print 1\n\nprint 2').body[1].line).toBe(3)
  })
})

describe('parse: errors', () => {
  test('P1 and P1b', () => {
    expect(errorOf('if')).toEqual({ line: 1, message: "You started an `if` but didn't say what to check.", tryInstead: 'if age is more than 18' })
    expect(errorOf('repeat until')).toEqual({
      line: 1,
      message: "You started a `repeat until` but didn't say what to wait for.",
      tryInstead: 'repeat until guess is secret',
    })
  })

  test('P2 missing block', () => {
    expect(errorOf('if yes\nprint 1')).toEqual({
      line: 1,
      message: 'The lines that belong to this `if` need to be indented under it.',
      tryInstead: '    print "Hello"',
    })
  })

  test('P3 unexpected indent', () => {
    expect(errorOf('print 1\n    print 2')).toEqual({
      line: 2,
      message: "This line is indented, but the line above doesn't start a block. Remove the spaces at the start.",
    })
  })

  test('P4 else without if', () => {
    expect(errorOf('else\n    print 1')).toEqual({ line: 1, message: '`else` needs an `if` just above it, at the same indentation.' })
  })

  test('otherwise points to else', () => {
    const IF = 'x = 1\nif x is 1\n    print 1\n'
    expect(errorOf(IF + 'otherwise\n    print 2')).toEqual({ line: 4, message: "`otherwise` isn't a Monsoon word. Did you mean `else`?", tryInstead: 'else' })
    expect(errorOf(IF + 'otherwise if x is 2\n    print 2')).toEqual({ line: 4, message: "`otherwise` isn't a Monsoon word. Did you mean `else`?", tryInstead: 'else if x is 2' })
  })

  test('otherwise with only a note after it points to else', () => {
    const IF = 'x = 1\nif x is 1\n    print 1\n'
    expect(errorOf(IF + 'otherwise # a note\n    print 2')).toEqual({ line: 4, message: "`otherwise` isn't a Monsoon word. Did you mean `else`?", tryInstead: 'else' })
  })

  test('otherwise, elif and elsif can be names', () => {
    expect(compile('otherwise = 3\nprint otherwise').ok).toBe(true)
    expect(compile('elif = 1\nelsif = 2\nprint elif + elsif').ok).toBe(true)
  })

  test('elif and elsif point to else if', () => {
    const IF = 'x = 1\nif x is 1\n    print 1\n'
    for (const w of ['elif', 'elsif']) {
      expect(errorOf(IF + `${w} x is 2\n    print 2`)).toEqual({ line: 4, message: `\`${w}\` isn't a Monsoon word. Did you mean \`else if\`?`, tryInstead: 'else if x is 2' })
    }
  })

  test('else if without a check', () => {
    expect(errorOf('x = 1\nif x is 1\n    print 1\nelse if\n    print 2')).toEqual({ line: 4, message: "You started an `if` but didn't say what to check.", tryInstead: 'else if age is more than 18' })
  })

  test('P5 and P6', () => {
    expect(errorOf('repeat')).toEqual({ line: 1, message: '`repeat` needs to know how many times or until when.', tryInstead: 'repeat 3 times' })
    expect(errorOf('for each')).toEqual({ line: 1, message: '`for each` needs a name and what to go through.', tryInstead: 'for each n from 1 to 10' })
  })

  test('P7 missing value', () => {
    expect(errorOf('score =')).toEqual({ line: 1, message: '`score =` needs a value after the =.', tryInstead: 'score = 0' })
  })

  test('P8 keyword as a name', () => {
    expect(errorOf('list = 3')).toEqual({
      line: 1,
      message: "`list` is a Monsoon word, so it can't be used as a name. Try another name, like `my_list`.",
    })
  })

  test('P9 not understood', () => {
    expect(errorOf('print )')).toEqual({ line: 1, message: "I didn't understand `)` here." })
  })

  test('P10 game words', () => {
    expect(errorOf('ball = circle red')).toEqual({ line: 1, message: '`circle` is a game word. Games are coming in a later version of Monsoon.' })
  })

  test('P11 to inside a block', () => {
    expect(errorOf('if yes\n    to f\n        print 1')).toEqual({
      line: 2,
      message: 'Make new words with `to` at the start of a line, not inside another block.',
    })
  })
})
