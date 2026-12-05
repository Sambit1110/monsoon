/** Words from other languages (and the old Monsoon word) that mean `else` or `else if`. */
export const OTHER_ELSE_WORDS: ReadonlySet<string> = new Set(['otherwise', 'elif', 'elsif'])

/** `else if` when something follows the word and it isn't `if`; otherwise `else`. */
export function elseSuggestion(rest: string): 'else' | 'else if' {
  const r = rest.trim()
  return r === '' || /^if\b/i.test(r) ? 'else' : 'else if'
}

/** The line with its first word (`otherwise`, `elif`, `elsif`) swapped for `else` or `else if`. */
export function elseLine(line: string): { word: 'else' | 'else if'; line: string } {
  const rest = line.trim().replace(/^\S+/, '')
  const word = elseSuggestion(rest)
  return { word, line: `${word}${rest}` }
}
