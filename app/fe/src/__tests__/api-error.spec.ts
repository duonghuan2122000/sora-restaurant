import { afterEach, describe, expect, it, vi } from 'vitest'
import { ApiError, api, fallbackMessage } from '@/lib/api'

function mockResponse(body: BodyInit | null, status: number) {
  vi.stubGlobal('fetch', vi.fn<typeof fetch>().mockResolvedValue(new Response(body, { status })))
}

async function catchError(): Promise<ApiError> {
  try {
    await api('/x')
  } catch (error) {
    return error as ApiError
  }
  throw new Error('không ném lỗi')
}

describe('đọc lỗi API theo quy ước N-12', () => {
  afterEach(() => vi.unstubAllGlobals())

  it('validation_failed: đọc mã, thông báo, lỗi theo trường (kể cả lồng nhau)', async () => {
    mockResponse(
      JSON.stringify({
        code: 'validation_failed',
        message: 'Dữ liệu không hợp lệ.',
        errors: { email: ['Email sai.', 'Email trùng.'], 'items.0.quantity': ['Phải lớn hơn 0.'] },
      }),
      422,
    )
    const error = await catchError()
    expect(error).toBeInstanceOf(ApiError)
    expect(error.status).toBe(422)
    expect(error.code).toBe('validation_failed')
    expect(error.message).toBe('Dữ liệu không hợp lệ.')
    expect(error.errors.email).toEqual(['Email sai.', 'Email trùng.'])
    expect(error.errors['items.0.quantity']).toEqual(['Phải lớn hơn 0.'])
  })

  it('lỗi có mã nghiệp vụ, không có errors', async () => {
    mockResponse(JSON.stringify({ code: 'table_closed', message: 'Bàn đã đóng.' }), 409)
    const error = await catchError()
    expect(error.code).toBe('table_closed')
    expect(error.message).toBe('Bàn đã đóng.')
    expect(error.errors).toEqual({})
  })

  it.each([
    [401, 'unauthenticated'],
    [403, 'forbidden'],
    [404, 'not_found'],
    [429, 'too_many_requests'],
    [500, 'server_error'],
  ])('trạng thái %i với mã %s', async (status, code) => {
    mockResponse(JSON.stringify({ code, message: 'Thông báo.' }), status)
    const error = await catchError()
    expect(error.status).toBe(status)
    expect(error.code).toBe(code)
  })

  it('body không phải JSON: thông báo tiếng Việt chung theo trạng thái', async () => {
    mockResponse('<html>Bad Gateway</html>', 502)
    const error = await catchError()
    expect(error.status).toBe(502)
    expect(error.code).toBe('unknown_error')
    expect(error.message).toBe(fallbackMessage(502))
    expect(error.errors).toEqual({})
  })

  it('JSON rỗng {}: giữ status 401 và thông báo chung', async () => {
    mockResponse('{}', 401)
    const error = await catchError()
    expect(error.status).toBe(401)
    expect(error.message).toBe('Bạn chưa đăng nhập.')
  })

  it('errors sai dạng bị bỏ qua phần không hợp lệ', async () => {
    mockResponse(JSON.stringify({ message: 'X', errors: { a: 'chuỗi', b: [1, 'ok'], c: [] } }), 422)
    const error = await catchError()
    expect(error.errors).toEqual({ b: ['ok'] })
  })

  it('mất kết nối: status 0, mã network_error, tiếng Việt', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn<typeof fetch>().mockRejectedValue(new TypeError('Failed to fetch')),
    )
    const error = await catchError()
    expect(error.status).toBe(0)
    expect(error.code).toBe('network_error')
    expect(error.message).toBe(fallbackMessage(0))
  })
})
