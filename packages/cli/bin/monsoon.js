#!/usr/bin/env node
import { readFileSync } from 'node:fs'
import { TerminalHost } from '@monsoon/runtime'
import { main } from '../dist/main.js'

const host = new TerminalHost(process.stdin, process.stdout)

const readFile = (path) => {
  try {
    return readFileSync(path, 'utf8')
  } catch (e) {
    if (e.code === 'ENOENT' || e.code === 'EISDIR') return null
    throw e
  }
}

const code = await main(process.argv.slice(2), {
  out: (text) => process.stdout.write(`${text}\n`),
  err: (text) => process.stderr.write(`${text}\n`),
  readFile,
  host,
  onInterrupt: (stop) => process.once('SIGINT', stop),
})

host.close()
process.exitCode = code
