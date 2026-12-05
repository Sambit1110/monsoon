import { describe, expect, test } from 'vitest'
import { compile } from '@monsoon/compiler'
import { createRuntime, toAnswer } from '@monsoon/runtime'

const GeneratorFunction = Object.getPrototypeOf(function* () {}).constructor

/** A tiny driver: answers `ask` from a list, ignores turns and waits, collects shown text. */
function runSource(source: string, answers: string[] = []): string[] {
  const result = compile(source)
  if (!result.ok) throw new Error(`compile failed: ${result.error.message}`)
  const shown: string[] = []
  const gen = new GeneratorFunction('$rt', result.js)(createRuntime((t) => shown.push(t)))
  let input: unknown
  for (let steps = 0; steps < 100000; steps++) {
    const r = gen.next(input)
    input = undefined
    if (r.done) return shown
    if (r.value?.kind === 'ask') input = toAnswer(answers.shift() ?? '')
  }
  throw new Error('program did not finish')
}

describe('compile', () => {
  test('shows a sum', () => {
    expect(compile('print 1 + 2').ok).toBe(true)
    expect(runSource('print 1 + 2')).toEqual(['3'])
  })

  test('reports the first error', () => {
    expect(compile('prnt 1')).toEqual({
      ok: false,
      error: { line: 1, message: "`prnt` isn't a Monsoon word. Did you mean `print`?", tryInstead: 'print 1' },
    })
  })

  test('an empty program or only notes', () => {
    expect(compile('').ok).toBe(true)
    expect(runSource('')).toEqual([])
    expect(runSource('# just a note\n')).toEqual([])
  })

  test('ask', () => {
    expect(runSource('name = ask "Name?"\nprint "Hi " + name', ['Asha'])).toEqual(['Hi Asha'])
  })

  test('words change top-level names and keep their own names to themselves', () => {
    const src = 'count = 0\nto bump\n    count = count + 1\n    bonus_points = 5\nbump\nbump\nprint count'
    expect(runSource(src)).toEqual(['2'])
    const result = compile(`${src}\nprint bonus_points`)
    expect(result).toEqual({
      ok: false,
      error: { line: 8, message: "`bonus_points` isn't a Monsoon word or a name you've made yet." },
    })
  })

  test('recursion', () => {
    const src = 'to fact with n\n    if n is 1\n        give back 1\n    give back n * (fact with n - 1)\nprint fact with 5'
    expect(runSource(src)).toEqual(['120'])
  })

  test('names with any letters, marks or digits run', () => {
    expect(runSource('side = 3\narea² = side * side\nprint area²\ny½ = 2\nprint y½\na⃝ = 1\nprint a⃝\nनाम = "आशा"\nprint नाम')).toEqual(['9', '2', '1', 'आशा'])
  })

  test('names that are JavaScript keywords', () => {
    expect(runSource('class = 3\nprint class')).toEqual(['3'])
  })

  test('for each, counting and over a list', () => {
    expect(runSource('for each n from 3 to 1\n    print n')).toEqual(['3', '2', '1'])
    expect(runSource('for each c in list "a", "b"\n    print c')).toEqual(['a', 'b'])
  })

  test('repeat until', () => {
    expect(runSource('x = 0\nrepeat until x is 3\n    x = x + 1\nprint x')).toEqual(['3'])
  })

  test('repeat, if/else, lists, maths', () => {
    const src = [
      'colours = list "red"',
      'add "blue" to colours',
      'repeat 2 times',
      '    print length of colours',
      'if item 2 of colours is "BLUE"',
      '    print "yes"',
      'else',
      '    print "no"',
      'print round 2.6 + -1',
    ].join('\n')
    expect(runSource(src)).toEqual(['2', '2', 'yes', '2'])
  })

  test('loops give the host a turn', () => {
    const result = compile('repeat 2 times\n    print 1')
    expect(result.ok && result.js).toContain('$rt.tick()')
  })
})
