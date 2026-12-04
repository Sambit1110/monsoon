import { createInterface, type Interface } from 'node:readline'
import type { Host } from '../run.js'

/** Runs a program in a terminal: `show` prints a line, `ask` reads one. */
export class TerminalHost implements Host {
  private lines: string[] = []
  private waiting: ((line: string) => void) | null = null
  private ended = false
  private reader: Interface

  constructor(
    input: NodeJS.ReadableStream,
    private output: NodeJS.WritableStream,
  ) {
    this.reader = createInterface({ input, terminal: false })
    this.reader.on('line', (line) => {
      if (this.waiting) {
        const resolve = this.waiting
        this.waiting = null
        resolve(line)
      } else {
        this.lines.push(line)
      }
    })
    this.reader.on('close', () => {
      this.ended = true
      if (this.waiting) {
        const resolve = this.waiting
        this.waiting = null
        resolve('')
      }
    })
  }

  show(text: string) {
    this.output.write(`${text}\n`)
  }

  ask(prompt: string): Promise<string> {
    this.output.write(`${prompt} `)
    const next = this.lines.shift()
    if (next !== undefined) return Promise.resolve(next)
    if (this.ended) return Promise.resolve('')
    return new Promise((resolve) => {
      this.waiting = resolve
    })
  }

  sleep(ms: number): Promise<void> {
    return new Promise((resolve) => setTimeout(resolve, ms))
  }

  close() {
    this.reader.close()
  }
}
