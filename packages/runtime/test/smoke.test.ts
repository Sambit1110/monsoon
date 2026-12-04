import { expect, test } from 'vitest'
import * as rt from '@monsoon/runtime'

test('runtime package loads', () => {
  expect(rt).toBeDefined()
})
