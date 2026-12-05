/** Words from other languages (and the old Monsoon word) that mean `else` or `else if`. */
export const OTHER_ELSE_WORDS: ReadonlySet<string> = new Set(['otherwise', 'elif', 'elsif'])

/** `else if` when something follows the word and it isn't `if`; otherwise `else`. */
export function elseSuggestion(rest: string): 'else' | 'else if' {
  const r = rest.trim()
  return r === '' || /^if\b/i.test(r) ? 'else' : 'else if'
}

/** The text without a trailing `# note` (a # inside text is kept). */
function withoutNote(text: string): string {
  let quoted = false
  for (let i = 0; i < text.length; i++) {
    if (/["“”]/.test(text[i])) quoted = !quoted
    else if (text[i] === '#' && !quoted) return text.slice(0, i)
  }
  return text
}

/** The line with its first word (`otherwise`, `elif`, `elsif`) swapped for `else` or `else if`. */
export function elseLine(line: string): { word: 'else' | 'else if'; line: string } {
  const rest = withoutNote(line.trim().replace(/^\S+/, '')).trimEnd()
  const word = elseSuggestion(rest)
  return { word, line: `${word}${rest}` }
}
