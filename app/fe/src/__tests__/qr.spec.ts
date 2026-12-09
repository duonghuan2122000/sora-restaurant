import { describe, expect, it } from 'vitest'
import { qrPngDataUrl, qrSvgString } from '@/lib/qr'
import { qrUrl } from '@/lib/tables'

describe('QR', () => {
  it('dựng URL theo mã chi nhánh và token', () => {
    expect(qrUrl('https://a.vn', 'sora-q1', 'tok')).toBe('https://a.vn/m/sora-q1/tok')
  })
  it('sinh SVG và PNG', async () => {
    expect(await qrSvgString('https://a.vn/m/x/y')).toContain('<svg')
    expect(await qrPngDataUrl('https://a.vn/m/x/y')).toMatch(/^data:image\/png;base64,/)
  })
})
