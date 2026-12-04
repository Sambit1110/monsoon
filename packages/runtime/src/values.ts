export class MonsoonList {
  constructor(public items: Value[]) {}
}

export type Value = number | string | boolean | MonsoonList

/** A number as the student sees it: rounded to 10 significant digits. Comparisons use this too. */
export function tidyNumber(n: number): number {
  return Number.isFinite(n) ? Number(n.toPrecision(10)) : n
}

/** How a value looks when shown to the student. Numbers never use e+ or e- notation. */
export function formatValue(v: Value): string {
  if (typeof v === 'number') {
    if (Object.is(v, -0)) return '0'
    if (Number.isSafeInteger(v)) return String(v)
    return v.toLocaleString('en-US', { useGrouping: false, maximumSignificantDigits: 10 })
  }
  if (typeof v === 'boolean') return v ? 'yes' : 'no'
  if (v instanceof MonsoonList) return v.items.map(formatValue).join(', ')
  return v
}

/** What `ask` gives back: a number when the answer is a number, otherwise the text as typed. */
export function toAnswer(typed: string): Value {
  const trimmed = typed.trim()
  return /^-?\d+(\.\d+)?$/.test(trimmed) && Number.isFinite(Number(trimmed)) ? Number(trimmed) : typed
}
