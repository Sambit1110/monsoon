export class MonsoonList {
  constructor(public items: Value[]) {}
}

export type Value = number | string | boolean | MonsoonList

/** How a value looks when shown to the student. */
export function formatValue(v: Value): string {
  if (typeof v === 'number') {
    if (Object.is(v, -0)) return '0'
    return Number.isInteger(v) ? String(v) : String(Number(v.toPrecision(10)))
  }
  if (typeof v === 'boolean') return v ? 'yes' : 'no'
  if (v instanceof MonsoonList) return v.items.map(formatValue).join(', ')
  return v
}

/** What `ask` gives back: a number when the answer is a number, otherwise the text as typed. */
export function toAnswer(typed: string): Value {
  const trimmed = typed.trim()
  return /^-?\d+(\.\d+)?$/.test(trimmed) ? Number(trimmed) : typed
}
