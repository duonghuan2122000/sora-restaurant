import { describe, expect, it } from 'vitest'
import { defaultRange, validateRange } from '@/lib/revenue'

describe('defaultRange', () => {
  it('7 ngày tính cả hôm nay theo giờ VN', () => {
    // 20:00 UTC ngày 9/12 = 03:00 ngày 10/12 giờ VN
    expect(defaultRange(new Date('2026-12-09T20:00:00Z'))).toEqual({
      from: '2026-12-04',
      to: '2026-12-10',
    })
  })
})

describe('validateRange', () => {
  it('hợp lệ → rỗng', () => expect(validateRange('2026-12-01', '2026-12-07')).toBe(''))
  it('thiếu ngày', () => expect(validateRange('', '2026-12-07')).not.toBe(''))
  it('from > to', () => expect(validateRange('2026-12-08', '2026-12-07')).not.toBe(''))
  it('đúng 92 ngày ok, 93 ngày lỗi', () => {
    expect(validateRange('2026-01-01', '2026-04-02')).toBe('')
    expect(validateRange('2026-01-01', '2026-04-03')).not.toBe('')
  })
})
