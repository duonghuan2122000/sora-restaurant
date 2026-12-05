import { beforeEach, describe, expect, it, vi } from 'vitest'
import * as client from '@/lib/api'
import { fetchBrand, saveBrand, validateBrand, type Brand } from '@/lib/brand'

vi.mock('@/lib/api', async (orig) => {
  const actual = await orig<typeof import('@/lib/api')>()
  return { ...actual, api: vi.fn<typeof actual.api>(), web: vi.fn<typeof actual.web>() }
})

const apiMock = vi.mocked(client.api)
const webMock = vi.mocked(client.web)

const ok: Brand = { name: 'Sora', logo_url: '', cover_url: '', brand_color: '#D4380D' }

describe('validateBrand', () => {
  it('hợp lệ', () => {
    expect(validateBrand(ok)).toEqual({})
    expect(validateBrand({ ...ok, brand_color: '' })).toEqual({})
  })
  it('tên rỗng hoặc quá 100 ký tự', () => {
    expect(validateBrand({ ...ok, name: '   ' }).name).toBeDefined()
    expect(validateBrand({ ...ok, name: 'a'.repeat(101) }).name).toBeDefined()
    expect(validateBrand({ ...ok, name: 'a'.repeat(100) }).name).toBeUndefined()
  })
  it('màu sai dạng', () => {
    for (const c of ['red', '#fff', '#GGGGGG', 'D4380D']) {
      expect(validateBrand({ ...ok, brand_color: c }).brand_color).toBeDefined()
    }
  })
  it('đường dẫn ảnh quá 500 ký tự', () => {
    const long = 'x'.repeat(501)
    const e = validateBrand({ ...ok, logo_url: long, cover_url: long })
    expect(e.logo_url).toBeDefined()
    expect(e.cover_url).toBeDefined()
  })
})

describe('fetchBrand / saveBrand', () => {
  beforeEach(() => {
    apiMock.mockReset()
    webMock.mockReset()
  })

  it('đọc công khai và đổi null thành chuỗi rỗng', async () => {
    apiMock.mockResolvedValue({ name: null, logo_url: null, cover_url: null, brand_color: null })
    expect(await fetchBrand()).toEqual({ name: '', logo_url: '', cover_url: '', brand_color: '' })
    expect(apiMock).toHaveBeenCalledWith('/brand')
  })

  it('lưu bằng PUT /brand với tên đã cắt khoảng trắng', async () => {
    webMock.mockResolvedValue({ ...ok, logo_url: null, cover_url: null })
    const saved = await saveBrand({ ...ok, name: '  Sora ' })
    const [path, init] = webMock.mock.calls[0]!
    expect(path).toBe('/brand')
    expect(init?.method).toBe('PUT')
    expect(JSON.parse(init?.body as string)).toEqual(ok)
    expect(saved.logo_url).toBe('')
  })
})
