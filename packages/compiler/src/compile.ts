import type { MonsoonError } from '@monsoon/runtime'
import type { Backend } from './backend.js'
import { check } from './checker.js'
import { jsBackend } from './js/generate.js'
import { parse } from './parser.js'
import { CompileError } from './tokens.js'

export type CompileResult = { ok: true; js: string } | { ok: false; error: MonsoonError }

/** Compile Monsoon source. Only the first mistake is reported. */
export function compile(source: string, backend: Backend = jsBackend): CompileResult {
  try {
    return { ok: true, js: backend.generate(check(parse(source), source)) }
  } catch (e) {
    if (e instanceof CompileError) return { ok: false, error: e.detail }
    throw e
  }
}
