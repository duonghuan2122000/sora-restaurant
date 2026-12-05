import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { routes } from '@/router'
import { homeFor, installAuthGuard, safeRedirect } from '@/router/guard'
import { setUnauthorizedHandler, web } from '@/lib/api'
import { useAuthStore, type AuthUser } from '@/stores/auth'

const owner: AuthUser = {
  id: 1,
  name: 'Chủ',
  email: 'owner@sora.test',
  phone: null,
  role: 'owner',
  branches: [],
}

function makeRouter() {
  const router = createRouter({ history: createMemoryHistory(), routes })
  installAuthGuard(router)
  return router
}

function mockMe(status: number, body: unknown = {}) {
  vi.stubGlobal(
    'fetch',
    vi.fn<typeof fetch>().mockResolvedValue(new Response(JSON.stringify(body), { status })),
  )
}

describe('safeRedirect', () => {
  it.each([
    ['/admin', '/admin'],
    ['/admin?x=1', '/admin?x=1'],
    ['//evil.com', null],
    ['https://evil.com', null],
    ['/\\evil', null],
    ['/login', null],
    [undefined, null],
    [['/a'], null],
  ])('%s -> %s', (input, expected) => {
    expect(safeRedirect(input)).toBe(expected)
  })
})

describe('chặn route', () => {
  beforeEach(() => setActivePinia(createPinia()))
  afterEach(() => vi.unstubAllGlobals())

  it('chưa đăng nhập: /admin và /kds chuyển về /login kèm redirect', async () => {
    mockMe(401)
    const router = makeRouter()
    await router.push('/admin')
    expect(router.currentRoute.value.name).toBe('login')
    expect(router.currentRoute.value.query.redirect).toBe('/admin')
    await router.push('/kds')
    expect(router.currentRoute.value.query.redirect).toBe('/kds')
  })

  it('chưa đăng nhập: trang khách /m và trang chủ vẫn vào được', async () => {
    mockMe(401)
    const router = makeRouter()
    await router.push('/m')
    expect(router.currentRoute.value.name).toBe('customer-home')
    await router.push('/')
    expect(router.currentRoute.value.name).toBe('home')
  })

  it('đã đăng nhập: vào /admin; mở /login bị chuyển về trang chủ theo vai trò', async () => {
    mockMe(200, owner)
    const router = makeRouter()
    await router.push('/admin')
    expect(router.currentRoute.value.name).toBe('admin-home')
    await router.push('/login')
    expect(router.currentRoute.value.path).toBe('/admin')
  })

  it('bếp mở /login được chuyển về /kds', () => {
    expect(homeFor({ ...owner, role: 'kitchen' })).toBe('/kds')
  })

  it('đã đăng nhập mở /login?redirect=/kds đi tới /kds; redirect ngoài bị bỏ', async () => {
    mockMe(200, owner)
    const router = makeRouter()
    await router.push('/login?redirect=/kds')
    expect(router.currentRoute.value.path).toBe('/kds')
    await router.push('/login?redirect=//evil.com')
    expect(router.currentRoute.value.path).toBe('/admin')
  })

  it('lỗi mạng khi khôi phục phiên: coi như chưa đăng nhập', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('mất mạng')))
    const router = makeRouter()
    await router.push('/admin')
    expect(router.currentRoute.value.name).toBe('login')
  })

  it('sau đăng xuất không vào lại được /admin', async () => {
    mockMe(200, owner)
    const router = makeRouter()
    await router.push('/admin')
    useAuthStore().clear()
    await router.push('/kds')
    expect(router.currentRoute.value.name).toBe('login')
  })
})

describe('401 giữa chừng', () => {
  afterEach(() => {
    vi.unstubAllGlobals()
    setUnauthorizedHandler(null)
  })

  it('gọi handler với yêu cầu thường nhưng không với /auth/*', async () => {
    const handler = vi.fn<() => void>()
    setUnauthorizedHandler(handler)
    vi.stubGlobal(
      'fetch',
      vi
        .fn<typeof fetch>()
        .mockImplementation(() => Promise.resolve(new Response('{}', { status: 401 }))),
    )
    await expect(web('/auth/me')).rejects.toMatchObject({ status: 401 })
    expect(handler).not.toHaveBeenCalled()
    await expect(web('/uploads/x')).rejects.toMatchObject({ status: 401 })
    expect(handler).toHaveBeenCalledTimes(1)
  })
})
