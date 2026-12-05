import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { ApiError, readXsrfToken, web } from '@/lib/api'
import { useAuthStore, type AuthUser } from '@/stores/auth'

const userFixture: AuthUser = {
  id: 1,
  name: 'Spike',
  email: 'spike@sora.test',
  phone: null,
  role: 'owner',
  branches: [],
}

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

  it('đăng xuất xóa sạch store kể cả khi máy chủ lỗi', async () => {
    const auth = useAuthStore()
    auth.user = { ...userFixture }
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('mất mạng')))
    await expect(auth.logout()).rejects.toMatchObject({ code: 'network_error' })
    expect(auth.user).toBeNull()
  })

  it('init chỉ hỏi máy chủ một lần', async () => {
    const fetchMock = vi
      .fn<typeof fetch>()
      .mockResolvedValue(new Response(JSON.stringify(userFixture), { status: 200 }))
    vi.stubGlobal('fetch', fetchMock)
    const auth = useAuthStore()
    await Promise.all([auth.init(), auth.init()])
    await auth.init()
    expect(fetchMock).toHaveBeenCalledTimes(1)
    expect(auth.user?.name).toBe('Spike')
  })

  it('login gửi trường login và password', async () => {
    const fetchMock = vi
      .fn<typeof fetch>()
      .mockResolvedValueOnce(new Response(null, { status: 204 }))
      .mockResolvedValueOnce(new Response(JSON.stringify(userFixture), { status: 200 }))
    vi.stubGlobal('fetch', fetchMock)
    await useAuthStore().login('0901234567', 'mk')
    const init = fetchMock.mock.calls[1]![1] as RequestInit
    expect(JSON.parse(init.body as string)).toEqual({ login: '0901234567', password: 'mk' })
  })

  it('login → logout', async () => {
    const user = userFixture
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
