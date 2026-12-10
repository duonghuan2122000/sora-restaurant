import { describe, expect, it } from 'vitest'
import { validateHours } from '@/lib/topItems'

describe('validateHours', () => {
  it('hợp lệ', () => expect(validateHours(0, 24)).toBe(''))
  it('từ >= đến', () => expect(validateHours(10, 10)).not.toBe(''))
  it('ngoài 0..24', () => expect(validateHours(-1, 5)).not.toBe(''))
})
