import { MonsoonRuntimeError, type MonsoonError } from './errors.js'
import { STOP, createRuntime, type Request, type RuntimeOptions } from './ops.js'
import { toAnswer, type Value } from './values.js'

/** Where a program's output goes and its answers come from. */
export interface Host {
  show(text: string): void
  ask(prompt: string): Promise<string>
  sleep(ms: number): Promise<void>
}

/** A host throws this from `ask` when there is no more input (the student pressed Ctrl+D, or a piped file ran out). The program stops quietly. */
export class InputEnded extends Error {
  constructor() {
    super('input ended')
  }
}

export type RunResult = { status: 'finished' } | { status: 'stopped' } | { status: 'error'; error: MonsoonError }

export interface RunHandle {
  done: Promise<RunResult>
  stop(): void
}

const RUNAWAY = 'Your program keeps using a word inside itself and never stops. Make sure it stops at some point.'
const OUR_BUG = 'Something went wrong inside Monsoon here. This is a bug in Monsoon, not in your code.'

type Program = Generator<Request, unknown, Value | undefined>
const GeneratorFunction = Object.getPrototypeOf(function* () {}).constructor as new (
  arg: string,
  body: string,
) => (rt: unknown) => Program

/** Run compiled Monsoon code (the body of a generator function taking `$rt`). */
export function run(js: string, host: Host, options: RuntimeOptions = {}): RunHandle {
  let stopped = false
  let wake: () => void = () => {}
  const stopSignal = new Promise<'stop'>((resolve) => {
    wake = () => resolve('stop')
  })
  const rt = createRuntime((text) => host.show(text), options)

  const drive = async (): Promise<RunResult> => {
    let program: Program
    try {
      program = new GeneratorFunction('$rt', js)(rt)
    } catch {
      return { status: 'error', error: { line: rt.currentLine, message: OUR_BUG } }
    }
    let input: Value | undefined
    try {
      for (;;) {
        if (stopped) return { status: 'stopped' }
        const step = program.next(input)
        input = undefined
        if (step.done) return { status: 'finished' }
        const request = step.value
        if (request.kind === 'ask') {
          const answer = await Promise.race([host.ask(request.prompt), stopSignal])
          if (answer === 'stop' && stopped) return { status: 'stopped' }
          input = toAnswer(answer)
        } else {
          await Promise.race([host.sleep(request.kind === 'wait' ? request.ms : 0), stopSignal])
          // Only a real sleep lets timers and Ctrl+C run, so only it starts a new time slice.
          rt.turned()
        }
      }
    } catch (e) {
      if (e === STOP) return { status: 'finished' }
      if (e instanceof InputEnded) return { status: 'stopped' }
      if (e instanceof MonsoonRuntimeError) return { status: 'error', error: e.detail }
      if (e instanceof RangeError) return { status: 'error', error: { line: rt.currentLine, message: RUNAWAY } }
      return { status: 'error', error: { line: rt.currentLine, message: OUR_BUG } }
    }
  }

  return {
    done: drive(),
    stop() {
      stopped = true
      wake()
    },
  }
}
