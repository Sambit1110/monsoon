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

  const result = compile('name = ask "Name?"\nshow "Hi " + name')
  if (!result.ok) throw new Error(result.error.message)
  const host = new TerminalHost(input, output)
  expect(await run(result.js, host).done).toEqual({ status: 'finished' })
  host.close()
  expect(written).toBe('Name? Hi Asha\n')
})
