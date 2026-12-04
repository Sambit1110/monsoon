import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { describe, expect, test } from 'vitest'
import { compile } from '@monsoon/compiler'
import { ScriptedHost, run } from '@monsoon/runtime'

const dir = new URL('../examples/', import.meta.url)
const examples = readdirSync(dir)
  .filter((f) => f.endsWith('.mon'))
  .map((f) => f.slice(0, -'.mon'.length))
  .sort()

interface Expected {
  answers: string[]
  transcript: string[]
}

describe('examples', () => {
  test('there are examples, each with an expected file', () => {
    expect(examples.length).toBeGreaterThanOrEqual(9)
    for (const name of examples) expect(existsSync(new URL(`expected/${name}.json`, dir)), name).toBe(true)
  })

  for (const name of examples) {
    test(name, async () => {
      const source = readFileSync(new URL(`${name}.mon`, dir), 'utf8')
      const expected = JSON.parse(readFileSync(new URL(`expected/${name}.json`, dir), 'utf8')) as Expected
      const compiled = compile(source)
      if (!compiled.ok) throw new Error(`Line ${compiled.error.line}: ${compiled.error.message}`)
      const host = new ScriptedHost(expected.answers)
      // random a to b gives a; random item of gives the first item
      expect(await run(compiled.js, host, { random: () => 0 }).done).toEqual({ status: 'finished' })
      expect(host.transcript).toEqual(expected.transcript)
    })
  }
})
