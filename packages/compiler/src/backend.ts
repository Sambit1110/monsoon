import type { CheckedProgram } from './checker.js'

/** The compiler's last step: turn a checked program into something a machine runs. */
export interface Backend {
  name: string
  generate(program: CheckedProgram): string
}
