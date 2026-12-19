import { describe, expect, it } from 'vitest'
import { qrPngDataUrl, qrSvgString } from '@/lib/qr'
import { branchQrUrl, qrUrl } from '@/lib/tables'

describe('QR', () => {
  it('dựng URL theo mã chi nhánh và token', () => {
    expect(qrUrl('https://a.vn', 'sora-q1', 'tok')).toBe('https://a.vn/m/sora-q1/tok')
  })
  it('dựng URL QR chung chi nhánh (D-09)', () => {
    expect(branchQrUrl('https://a.vn', 'sora-q1')).toBe('https://a.vn/m/b/sora-q1')
  })
  it('sinh SVG và PNG', async () => {
    expect(await qrSvgString('https://a.vn/m/x/y')).toContain('<svg')
    expect(await qrPngDataUrl('https://a.vn/m/x/y')).toMatch(/^data:image\/png;base64,/)
  })
})
