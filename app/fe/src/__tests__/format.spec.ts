import { describe, expect, it } from 'vitest'
import {
  formatDate,
  formatDateTime,
  formatSellFrom,
  formatTime,
  formatTimeRange,
  formatVnd,
} from '@/lib/format'

describe('formatVnd', () => {
  it('định dạng tiền VNĐ', () => {
    expect(formatVnd(45000)).toBe('45.000 đ')
    expect(formatVnd(0)).toBe('0 đ')
    expect(formatVnd(1250000)).toBe('1.250.000 đ')
    expect(formatVnd(999)).toBe('999 đ')
  })
  it('số âm, số lẻ, chuỗi số', () => {
    expect(formatVnd(-5000)).toBe('-5.000 đ')
    expect(formatVnd(1234.6)).toBe('1.235 đ')
    expect(formatVnd('45000')).toBe('45.000 đ')
  })
  it('đầu vào không hợp lệ hiện —', () => {
    expect(formatVnd(null)).toBe('—')
    expect(formatVnd(undefined)).toBe('—')
    expect(formatVnd('')).toBe('—')
    expect(formatVnd(NaN)).toBe('—')
    expect(formatVnd('abc')).toBe('—')
  })
})

describe('formatTime', () => {
  it('từ chuỗi giờ', () => {
    expect(formatTime('06:00')).toBe('6:00')
    expect(formatTime('18:30')).toBe('18:30')
    expect(formatTime('06:05:00')).toBe('6:05')
  })
  it('từ thời điểm theo giờ Việt Nam', () => {
    expect(formatTime('2026-12-04T23:00:00Z')).toBe('6:00')
  })
  it('không hợp lệ hiện —', () => {
    expect(formatTime('')).toBe('—')
    expect(formatTime(null)).toBe('—')
    expect(formatTime('25:00')).toBe('—')
  })
})

describe('formatDate / formatDateTime', () => {
  it('đúng ngày theo giờ Việt Nam (qua nửa đêm UTC)', () => {
    expect(formatDate('2026-12-04T20:00:00Z')).toBe('05/12/2026')
    expect(formatDateTime('2026-12-04T20:00:00Z')).toBe('03:00 05/12/2026')
    expect(formatDateTime('2026-12-05T11:30:00Z')).toBe('18:30 05/12/2026')
  })
  it('không hợp lệ hiện —', () => {
    expect(formatDate('không phải ngày')).toBe('—')
    expect(formatDateTime(undefined)).toBe('—')
  })
})

describe('formatTimeRange / formatSellFrom', () => {
  it('khung giờ và nhãn bán từ', () => {
    expect(formatTimeRange('06:00', '10:00')).toBe('6:00–10:00')
    expect(formatSellFrom('06:00')).toBe('Bán từ 6:00')
  })
  it('không hợp lệ hiện —', () => {
    expect(formatTimeRange('06:00', null)).toBe('—')
    expect(formatSellFrom('')).toBe('—')
  })
})
