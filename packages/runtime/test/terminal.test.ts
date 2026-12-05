import { PassThrough } from 'node:stream'
import { expect, test } from 'vitest'
import { compile } from '@monsoon/compiler'
import { TerminalHost, run } from '@monsoon/runtime'

test('the terminal host prints and reads lines', async () => {
  const input = new PassThrough()
  const output = new PassThrough()
  let written = ''
  output.on('data', (chunk) => (written += chunk))
  input.end('Asha\n')

  const result = compile('name = ask "Name?"\nprint "Hi " + name')
  if (!result.ok) throw new Error(result.error.message)
  const host = new TerminalHost(input, output)
  expect(await run(result.js, host).done).toEqual({ status: 'finished' })
  host.close()
  expect(written).toBe('Name? Hi Asha\n')
})

const askLoop = 'answer = ask "Type quit to stop"\nrepeat until answer is "quit"\n    answer = ask "Type quit to stop"\nprint "bye"'

test('when input ends, a program that keeps asking stops quietly', { timeout: 2000 }, async () => {
  const input = new PassThrough()
  const output = new PassThrough()
  let written = ''
  output.on('data', (chunk) => (written += chunk))
  input.end('hello\n')

  const result = compile(askLoop)
  if (!result.ok) throw new Error(result.error.message)
  const host = new TerminalHost(input, output)
  expect(await run(result.js, host).done).toEqual({ status: 'stopped' })
  host.close()
  expect(written).toBe('Type quit to stop Type quit to stop ')
})

test('stop works while answers arrive instantly', { timeout: 2000 }, async () => {
  const result = compile(askLoop)
  if (!result.ok) throw new Error(result.error.message)
  const host = { show() {}, ask: async () => 'again', sleep: () => new Promise<void>((r) => setTimeout(r, 0)) }
  const handle = run(result.js, host)
  setTimeout(() => handle.stop(), 50)
  expect(await handle.done).toEqual({ status: 'stopped' })
})

test('closing the terminal host ends a wait at once', { timeout: 2000 }, async () => {
  const host = new TerminalHost(new PassThrough(), new PassThrough())
  const waiting = host.sleep(20_000)
  host.close()
  await waiting
})
