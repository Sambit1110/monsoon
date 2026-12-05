import { expect, test } from 'vitest'
import { formatError } from '@monsoon/runtime'

test('formatError without a suggestion', () => {
  expect(formatError({ line: 4, message: 'Oops.' })).toBe('Line 4: Oops.')
})

test('formatError with a suggestion', () => {
  expect(formatError({ line: 4, message: 'Oops.', tryInstead: 'print "hi"' })).toBe('Line 4: Oops.\nTry: print "hi"')
})
