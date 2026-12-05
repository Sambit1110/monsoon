import { describe, expect, test } from 'vitest'
import { CompileError, tokenize } from '@monsoon/compiler'

function errorOf(source: string) {
  try {
    tokenize(source)
  } catch (e) {
    if (e instanceof CompileError) return e.detail
    throw e
  }
  throw new Error('expected a CompileError')
}

const kinds = (source: string) => tokenize(source).map((t) => t.kind)

describe('tokenize', () => {
  test('a simple assignment', () => {
    const tokens = tokenize('score = 5\n')
    expect(tokens.map((t) => t.kind)).toEqual(['name', 'symbol', 'number', 'newline', 'eof'])
    expect(tokens.slice(0, 3).map((t) => t.value)).toEqual(['score', '=', '5'])
  })

  test('capitals are ignored in words and names', () => {
    expect(tokenize('Print "Hi"')[0]).toMatchObject({ kind: 'word', value: 'print' })
    expect(tokenize('Score')[0].value).toBe('score')
  })

  test('indentation becomes indent and dedent tokens', () => {
    expect(kinds('if yes\n    print 1\nprint 2')).toEqual([
      'word', 'word', 'newline', 'indent', 'word', 'number', 'newline', 'dedent', 'word', 'number', 'newline', 'eof',
    ])
  })

  test('tab indentation works like spaces', () => {
    expect(kinds('if yes\n\tprint 1\nprint 2')).toEqual(kinds('if yes\n    print 1\nprint 2'))
  })

  test('mixing tabs and spaces is T2', () => {
    expect(errorOf('if yes\n \tprint 1')).toEqual({
      line: 2,
      message: 'This line mixes tabs and spaces at the start. Indent with only spaces or only tabs.',
    })
  })

  test('a line that lines up with nothing is T3', () => {
    expect(errorOf('if yes\n        print 1\n    print 2')).toEqual({
      line: 3,
      message: "This line doesn't line up with any line above it. Move it so it lines up with the block it belongs to.",
    })
  })

  test('unfinished text is T1', () => {
    expect(errorOf('print "hi')).toEqual({
      line: 1,
      message: 'This text has no closing ". Add " at the end of the text.',
      tryInstead: 'print "hi"',
    })
  })

  test('an unknown symbol is T4', () => {
    expect(errorOf('print 5 @ 2')).toEqual({ line: 1, message: "Monsoon doesn't use the symbol `@`." })
  })

  test('curly quotes make text', () => {
    expect(tokenize('print “hi”')[1]).toMatchObject({ kind: 'text', value: 'hi' })
  })

  test('notes and blank lines make no tokens', () => {
    const tokens = tokenize('print 1 # a note\n\n# only a note\n')
    expect(tokens.map((t) => t.value)).toEqual(['print', '1', '', ''])
    expect(tokens.map((t) => t.kind)).toEqual(['word', 'number', 'newline', 'eof'])
  })

  test('Windows line endings behave like plain ones', () => {
    expect(tokenize('if yes\r\n    print 1\r\n')).toEqual(tokenize('if yes\n    print 1\n'))
  })

  test('Hindi and emoji in text and notes', () => {
    const tokens = tokenize('print "नमस्ते 🌧️" # टिप्पणी')
    expect(tokens.filter((t) => t.kind === 'text')).toEqual([{ kind: 'text', value: 'नमस्ते 🌧️', line: 1 }])
  })

  test('a note can hold anything, even symbols other languages use', () => {
    for (const note of ['# passes if score > 50', '# done;', '# step 1:', '# check x {', '# x == 1', '# score += 1', '# list[0]', '# print(x)']) {
      expect(kinds(`print 1 ${note}`), note).toEqual(['word', 'number', 'newline', 'eof'])
    }
  })

  test('a byte order mark at the start of the file is ignored', () => {
    expect(tokenize('\uFEFFprint "hi"')).toEqual(tokenize('print "hi"'))
  })

  test('non-breaking spaces pasted from a website work like spaces', () => {
    expect(tokenize('if yes\n\u00A0\u00A0\u00A0\u00A0print\u00A0"hi"')).toEqual(tokenize('if yes\n    print "hi"'))
  })

  test('a hidden character is described, not shown', () => {
    expect(errorOf('print\u200B1')).toEqual({
      line: 1,
      message: "This line has a hidden character that Monsoon doesn't use. It often comes from copying code from a website. Delete it, or type the line again.",
    })
  })
})
