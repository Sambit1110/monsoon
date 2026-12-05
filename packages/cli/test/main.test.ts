import { describe, expect, test } from 'vitest'
import { ScriptedHost } from '@monsoon/runtime'
import { main, type CliIO } from '../src/main.js'

const USAGE = `Monsoon — a programming language for first-time coders

  monsoon run <file.mon>     run a program
  monsoon check <file.mon>   look for mistakes without running`

function fakeIO(files: Record<string, string>, answers: string[] = []) {
  const out: string[] = []
  const err: string[] = []
  const host = new ScriptedHost(answers)
  const io: CliIO = {
    out: (t) => out.push(t),
    err: (t) => err.push(t),
    readFile: (p) => files[p] ?? null,
    host,
    onInterrupt: () => {},
  }
  return { io, out, err, host }
}

describe('monsoon run', () => {
  test('runs a program', async () => {
    const f = fakeIO({ 'hello.mon': 'print "Hello"' })
    expect(await main(['run', 'hello.mon'], f.io)).toBe(0)
    expect(f.host.transcript).toEqual(['Hello'])
  })

  test('a missing file', async () => {
    const f = fakeIO({})
    expect(await main(['run', 'missing.mon'], f.io)).toBe(1)
    expect(f.err).toEqual(["Can't find missing.mon. Check the file name and the folder you're in."])
  })

  test('a compile mistake', async () => {
    const f = fakeIO({ 'bad.mon': 'prnt 1' })
    expect(await main(['run', 'bad.mon'], f.io)).toBe(1)
    expect(f.err[0].startsWith("Line 1: `prnt` isn't a Monsoon word.")).toBe(true)
  })

  test('a mistake while running', async () => {
    const f = fakeIO({ 'oops.mon': 'print 1 / 0' })
    expect(await main(['run', 'oops.mon'], f.io)).toBe(1)
    expect(f.err).toEqual(["Line 1: You can't divide by zero."])
  })

  test('an empty file', async () => {
    const f = fakeIO({ 'empty.mon': '' })
    expect(await main(['run', 'empty.mon'], f.io)).toBe(0)
    expect(f.out).toEqual([])
    expect(f.err).toEqual([])
    expect(f.host.transcript).toEqual([])
  })
})

describe('monsoon check', () => {
  test('no problems', async () => {
    const f = fakeIO({ 'good.mon': 'print 1' })
    expect(await main(['check', 'good.mon'], f.io)).toBe(0)
    expect(f.out).toEqual(['No problems found in good.mon.'])
  })

  test('a problem', async () => {
    const f = fakeIO({ 'bad.mon': 'prnt 1' })
    expect(await main(['check', 'bad.mon'], f.io)).toBe(1)
    expect(f.err).toHaveLength(1)
  })
})

describe('help', () => {
  test('no arguments and --help show usage', async () => {
    for (const argv of [[], ['help'], ['--help']]) {
      const f = fakeIO({})
      expect(await main(argv, f.io)).toBe(0)
      expect(f.out).toEqual([USAGE])
    }
  })

  test('an unknown command', async () => {
    const f = fakeIO({})
    expect(await main(['fly'], f.io)).toBe(1)
    expect(f.err).toEqual([USAGE])
  })

  test('--version', async () => {
    const f = fakeIO({})
    expect(await main(['--version'], f.io)).toBe(0)
    expect(f.out).toEqual(['0.1.0'])
  })
})
