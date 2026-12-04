import { describe, expect, test } from 'vitest'
import { MonsoonList, formatValue, toAnswer } from '@monsoon/runtime'

describe('formatValue', () => {
  test('numbers', () => {
    expect(formatValue(0.1 + 0.2)).toBe('0.3')
    expect(formatValue(7)).toBe('7')
    expect(formatValue(-2.5)).toBe('-2.5')
  })
  test('yes and no', () => {
    expect(formatValue(true)).toBe('yes')
    expect(formatValue(false)).toBe('no')
  })
  test('lists and text', () => {
    expect(formatValue(new MonsoonList(['a', 2]))).toBe('a, 2')
    expect(formatValue('नमस्ते')).toBe('नमस्ते')
  })
})

describe('formatValue for very big and very small numbers', () => {
  test('never uses e+ or e- notation', () => {
    expect(formatValue(2 ** 53 - 1)).toBe('9007199254740991')
    // past the biggest exact whole number, round to 10 significant digits rather than show wrong digits
    expect(formatValue(2 ** 63)).toBe('9223372037000000000')
    expect(formatValue(15511210043330985984000000)).toBe('15511210040000000000000000')
    expect(formatValue(1e-7)).toBe('0.0000001')
    expect(formatValue(1 / 3)).toBe('0.3333333333')
    expect(formatValue(123456789.123456)).toBe('123456789.1')
    expect(formatValue(-0.5)).toBe('-0.5')
  })
})

describe('toAnswer', () => {
  test('numbers become numbers', () => {
    expect(toAnswer(' 42 ')).toBe(42)
    expect(toAnswer('-3.5')).toBe(-3.5)
  })
  test('anything else stays text', () => {
    expect(toAnswer('9'.repeat(400))).toBe('9'.repeat(400))
    expect(toAnswer('Asha')).toBe('Asha')
    expect(toAnswer('4 cats')).toBe('4 cats')
  })
})
