import type { Host } from '../run.js'

/** A host for tests and golden files: answers come from a list, everything is recorded. */
export class ScriptedHost implements Host {
  transcript: string[] = []
  private answers: string[]

  constructor(answers: string[]) {
    this.answers = [...answers]
  }

  show(text: string) {
    this.transcript.push(text)
  }

  async ask(prompt: string): Promise<string> {
    const answer = this.answers.shift()
    if (answer === undefined) throw new Error(`ScriptedHost: no answer left for "${prompt}"`)
    this.transcript.push(`? ${prompt} → ${answer}`)
    return answer
  }

  /** Waits for the next timer tick only, so tests stay fast but timers (like stop) still run. */
  sleep(): Promise<void> {
    return new Promise((resolve) => setTimeout(resolve, 0))
  }
}
