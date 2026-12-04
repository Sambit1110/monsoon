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

describe('toAnswer', () => {
  test('numbers become numbers', () => {
    expect(toAnswer(' 42 ')).toBe(42)
    expect(toAnswer('-3.5')).toBe(-3.5)
  })
  test('anything else stays text', () => {
    expect(toAnswer('Asha')).toBe('Asha')
    expect(toAnswer('4 cats')).toBe('4 cats')
  })
})
