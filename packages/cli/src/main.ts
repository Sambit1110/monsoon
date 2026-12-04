import { readFileSync } from 'node:fs'
import { compile } from '@monsoon/compiler'
import { formatError, run, type Host } from '@monsoon/runtime'

export interface CliIO {
  out(text: string): void
  err(text: string): void
  /** The file's text, or null when there is no such file. */
  readFile(path: string): string | null
  host: Host
  onInterrupt(stop: () => void): void
}

const USAGE = `Monsoon — a programming language for first-time coders

  monsoon run <file.mon>     run a program
  monsoon check <file.mon>   look for mistakes without running`

function version(): string {
  const pkg = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8')) as { version: string }
  return pkg.version
}

/** The `monsoon` command. Returns the exit code. */
export async function main(argv: string[], io: CliIO): Promise<number> {
  const [command, file] = argv

  if (command === undefined || command === 'help' || command === '--help') {
    io.out(USAGE)
    return 0
  }
  if (command === '--version') {
    io.out(version())
    return 0
  }
  if ((command !== 'run' && command !== 'check') || file === undefined) {
    io.err(USAGE)
    return 1
  }

  const source = io.readFile(file)
  if (source === null) {
    io.err(`Can't find ${file}. Check the file name and the folder you're in.`)
    return 1
  }

  const compiled = compile(source)
  if (!compiled.ok) {
    io.err(formatError(compiled.error))
    return 1
  }
  if (command === 'check') {
    io.out(`No problems found in ${file}.`)
    return 0
  }

  const handle = run(compiled.js, io.host)
  io.onInterrupt(() => handle.stop())
  const result = await handle.done
  if (result.status === 'error') {
    io.err(formatError(result.error))
    return 1
  }
  return 0
}
