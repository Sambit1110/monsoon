/** An error a student can see: always about one line of their program. */
export interface MonsoonError {
  line: number
  message: string
  tryInstead?: string
}

/** Thrown while a program runs. */
export class MonsoonRuntimeError extends Error {
  constructor(public detail: MonsoonError) {
    super(detail.message)
    this.name = 'MonsoonRuntimeError'
  }
}

export function formatError(e: MonsoonError): string {
  const first = `Line ${e.line}: ${e.message}`
  return e.tryInstead ? `${first}\nTry: ${e.tryInstead}` : first
}
