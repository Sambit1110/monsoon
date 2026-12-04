import type { MonsoonError } from '@monsoon/runtime'

const QUOTE = /["“”]/

/** Split a line into pieces outside and inside text, so habits are only looked for outside text. */
function pieces(line: string): { text: string; quoted: boolean }[] {
  const out: { text: string; quoted: boolean }[] = []
  let current = ''
  let quoted = false
  for (const c of line) {
    if (QUOTE.test(c)) {
      if (!quoted) {
        if (current) out.push({ text: current, quoted: false })
        current = c
        quoted = true
      } else {
        out.push({ text: current + c, quoted: true })
        current = ''
        quoted = false
      }
    } else {
      current += c
    }
  }
  if (current) out.push({ text: current, quoted })
  return out
}

/** Apply `fn` to the parts of the line that are not inside text. */
function outsideText(line: string, fn: (part: string) => string): string {
  return pieces(line)
    .map((p) => (p.quoted ? p.text : fn(p.text)))
    .join('')
}

const tidy = (line: string) => line.replace(/[ \t]+/g, ' ').trim()
const dropColon = (line: string) => line.replace(/\s*:\s*$/, '')

const NAME = '[\\p{L}][\\p{L}\\p{N}\\p{M}_]*'

export function findHabit(line: string, lineNo: number): MonsoonError | null {
  const masked = outsideText(line, (p) => p).replace(/["“”][^"“”]*["“”]/g, '""')
  const plain = line.trim()
  const make = (message: string, tryInstead?: string): MonsoonError =>
    tryInstead === undefined ? { line: lineNo, message } : { line: lineNo, message, tryInstead }

  // H1: print(...) or print ...
  const print = /^\s*print\s*\((.*)\)\s*;?\s*$/.exec(line)
  if (/^\s*print\s*\(/.test(masked)) {
    return make('In Monsoon, use `show` to put text on the screen.', print ? `show ${print[1].trim()}` : undefined)
  }
  const bare = /^\s*print\s+(?!=)(.+?)\s*;?\s*$/.exec(line)
  if (bare && /^\s*print\s+(?!=)/.test(masked)) {
    return make('In Monsoon, use `show` to put text on the screen.', `show ${bare[1]}`)
  }

  // H5: list[0]
  const indexRe = new RegExp(`(${NAME})\\s*\\[\\s*(\\d+)\\s*\\]`, 'u')
  if (indexRe.test(masked)) {
    const fixed = outsideText(plain, (p) =>
      p.replace(new RegExp(indexRe.source, 'gu'), (_m, name: string, n: string) => `item ${Number(n) + 1} of ${name}`),
    )
    return make('Lists start at 1 in Monsoon.', fixed)
  }

  // H4: score++, score += 1
  const H4 = 'Monsoon changes a value with `=` and `+`.'
  const step = new RegExp(`^\\s*(${NAME})\\s*(\\+\\+|--)\\s*;?\\s*$`, 'u').exec(masked)
  if (step) return make(H4, `${step[1]} = ${step[1]} ${step[2][0]} 1`)
  const compound = new RegExp(`^\\s*(${NAME})\\s*([+\\-*/])=\\s*(.+?)\\s*;?\\s*$`, 'u').exec(line)
  if (compound && /[+\-*/]=/.test(masked) && !/[=!<>]=\s*$/.test(compound[3])) {
    return make(H4, `${compound[1]} = ${compound[1]} ${compound[2]} ${compound[3]}`)
  }

  // H2: comparison symbols
  if (/!=|>=|<=|[<>]/.test(masked)) {
    const fixed = outsideText(plain, (p) =>
      p
        .replace(/\s*!=\s*/g, ' is not ')
        .replace(/\s*>=\s*/g, ' is at least ')
        .replace(/\s*<=\s*/g, ' is at most ')
        .replace(/\s*>\s*/g, ' is more than ')
        .replace(/\s*<\s*/g, ' is less than '),
    )
    return make('Monsoon uses words instead of symbols.', tidy(dropColon(fixed)))
  }

  // H3: = or == used to compare
  const isCheck = /^\s*(if|otherwise\s+if|repeat\s+until)\b/i.test(masked)
  if (masked.includes('==') || (isCheck && masked.includes('='))) {
    const fixed = outsideText(plain, (p) => p.replace(/\s*==?\s*/g, ' is '))
    return make('To compare, use `is`.', tidy(dropColon(fixed)))
  }

  // H8: braces
  if (/[{}]/.test(masked)) {
    return make('Monsoon uses indentation instead of { and }. Indent the lines that belong to a block.')
  }

  // H7: semicolons
  if (masked.includes(';')) {
    return make("Monsoon doesn't need `;` at the end of a line.", tidy(outsideText(plain, (p) => p.replace(/;/g, ''))))
  }

  // H6: colon at the end
  if (/:\s*$/.test(masked)) {
    return make("Monsoon doesn't need a colon at the end of a line.", dropColon(plain))
  }

  return null
}
