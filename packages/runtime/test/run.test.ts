import { describe, expect, test } from 'vitest'
import { compile } from '@monsoon/compiler'
import { ScriptedHost, run, type Host } from '@monsoon/runtime'

function js(source: string): string {
  const result = compile(source)
  if (!result.ok) throw new Error(result.error.message)
  return result.js
}

describe('run', () => {
  test('a finished program', async () => {
    const host = new ScriptedHost([])
    expect(await run(js('print "hi"'), host).done).toEqual({ status: 'finished' })
    expect(host.transcript).toEqual(['hi'])
  })

  test('ask gives back numbers as numbers', async () => {
    const host = new ScriptedHost(['13'])
    await run(js('age = ask "Age?"\nprint age + 1'), host).done
    expect(host.transcript).toEqual(['? Age? → 13', '14'])
  })

  test('stop ends the program normally', async () => {
    const host = new ScriptedHost([])
    expect(await run(js('print 1\nstop\nprint 2'), host).done).toEqual({ status: 'finished' })
    expect(host.transcript).toEqual(['1'])
  })

  test('a runtime mistake', async () => {
    expect(await run(js('print item 3 of list "a"'), new ScriptedHost([])).done).toEqual({
      status: 'error',
      error: { line: 1, message: 'This list has 1 item, so there is no item 3.' },
    })
  })

  test('a loop that never ends can be stopped', async () => {
    const handle = run(js('x = 0\nrepeat until x is -1\n    x = x + 1'), new ScriptedHost([]))
    setTimeout(() => handle.stop(), 50)
    const started = Date.now()
    expect(await handle.done).toEqual({ status: 'stopped' })
    expect(Date.now() - started).toBeLessThan(1000)
  })

  test('wait asks the host to sleep', async () => {
    const slept: number[] = []
    const host: Host = { show() {}, ask: async () => '', sleep: async (ms) => void slept.push(ms) }
    await run(js('wait 0.2 seconds'), host).done
    expect(slept).toContain(200)
  })

  test('a word that uses itself forever', async () => {
    expect(await run(js('to loop\n    loop\nloop'), new ScriptedHost([])).done).toEqual({
      status: 'error',
      error: {
        line: 2,
        message: 'Your program keeps using a word inside itself and never stops. Make sure it stops at some point.',
      },
    })
  })

  test('a bug inside Monsoon never shows JavaScript', async () => {
    const result = await run('$rt.at(4); null.x;', new ScriptedHost([])).done
    expect(result).toEqual({
      status: 'error',
      error: { line: 4, message: 'Something went wrong inside Monsoon here. This is a bug in Monsoon, not in your code.' },
    })
    expect(JSON.stringify(result)).not.toContain('TypeError')
  })
})
