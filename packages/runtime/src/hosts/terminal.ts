import { createInterface, type Interface } from 'node:readline'
import { InputEnded, type Host } from '../run.js'

/** Runs a program in a terminal: `show` prints a line, `ask` reads one. */
export class TerminalHost implements Host {
  private lines: string[] = []
  private waiting: { resolve: (line: string) => void; reject: (e: Error) => void } | null = null
  private ended = false
  private sleeps = new Map<ReturnType<typeof setTimeout>, () => void>()
  private reader: Interface

  constructor(
    input: NodeJS.ReadableStream,
    private output: NodeJS.WritableStream,
  ) {
    this.reader = createInterface({ input, terminal: false })
    this.reader.on('line', (line) => {
      if (this.waiting) {
        const { resolve } = this.waiting
        this.waiting = null
        resolve(line)
      } else {
        this.lines.push(line)
      }
    })
    this.reader.on('close', () => {
      this.ended = true
      if (this.waiting) {
        const { reject } = this.waiting
        this.waiting = null
        reject(new InputEnded())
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
    if (this.ended) return Promise.reject(new InputEnded())
    return new Promise((resolve, reject) => {
      this.waiting = { resolve, reject }
    })
  }

  sleep(ms: number): Promise<void> {
    return new Promise((resolve) => {
      const timer = setTimeout(() => {
        this.sleeps.delete(timer)
        resolve()
      }, ms)
      this.sleeps.set(timer, resolve)
    })
  }

  /** Stops reading input and ends any wait still running, so the process can exit. */
  close() {
    this.reader.close()
    for (const [timer, resolve] of this.sleeps) {
      clearTimeout(timer)
      resolve()
    }
    this.sleeps.clear()
  }
}
