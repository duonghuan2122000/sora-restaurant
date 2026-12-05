import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { ApiError, readXsrfToken, web } from '@/lib/api'
import { useAuthStore } from '@/stores/auth'

describe('readXsrfToken', () => {
  it('đọc và giải mã cookie XSRF-TOKEN', () => {
    expect(readXsrfToken('a=1; XSRF-TOKEN=abc%3D; b=2')).toBe('abc=')
    expect(readXsrfToken('a=1')).toBeNull()
  })
})

describe('web()', () => {
  beforeEach(() => {
    document.cookie = 'XSRF-TOKEN=tok%3D'
  })
  afterEach(() => vi.unstubAllGlobals())

  it('gửi cookie và header X-XSRF-TOKEN', async () => {
    const fetchMock = vi.fn<typeof fetch>().mockResolvedValue(new Response('{}', { status: 200 }))
    vi.stubGlobal('fetch', fetchMock)
    await web('/auth/me')
    const init = fetchMock.mock.calls[0]![1] as RequestInit
    expect(init.credentials).toBe('include')
    expect((init.headers as Record<string, string>)['X-XSRF-TOKEN']).toBe('tok=')
  })

  it('ném ApiError 401 khi chưa đăng nhập', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn<typeof fetch>().mockResolvedValue(new Response('{}', { status: 401 })),
    )
    await expect(web('/auth/me')).rejects.toMatchObject({ status: 401 })
    await expect(web('/auth/me')).rejects.toBeInstanceOf(ApiError)
  })
})

describe('auth store', () => {
  beforeEach(() => setActivePinia(createPinia()))
  afterEach(() => vi.unstubAllGlobals())

  it('fetchUser: 401 → user null', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn<typeof fetch>().mockResolvedValue(new Response('{}', { status: 401 })),
    )
    const auth = useAuthStore()
    await auth.fetchUser()
    expect(auth.user).toBeNull()
  })

  it('login → logout', async () => {
    const user = { id: 1, name: 'Spike', email: 'spike@sora.test' }
    vi.stubGlobal(
      'fetch',
      vi
        .fn()
        .mockResolvedValueOnce(new Response(null, { status: 204 }))
        .mockResolvedValueOnce(new Response(JSON.stringify(user), { status: 200 }))
        .mockResolvedValueOnce(new Response(null, { status: 204 })),
    )
    const auth = useAuthStore()
    await auth.login('spike@sora.test', 'x')
    expect(auth.user).toEqual(user)
    await auth.logout()
    expect(auth.user).toBeNull()
  })
})
