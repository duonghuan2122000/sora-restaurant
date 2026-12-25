import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { routes } from '@/router'
import { installAuthGuard } from '@/router/guard'
import { useAuthStore } from '@/stores/auth'

// P-08: OwnItemNotifications (trong AdminLayout) mở kênh `user.{id}`; không cần Echo thật ở đây.
vi.mock('@/lib/echo', () => import('./fixtures/echo'))

const user = {
  id: 1,
  name: 'Chủ',
  email: 'o@sora.test',
  phone: null,
  role: 'owner',
  branches: [],
}

async function setup(path = '/login') {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({ history: createMemoryHistory(), routes })
  installAuthGuard(router)
  await router.push(path)
  const wrapper = mount({ template: '<RouterView />' }, { global: { plugins: [router, pinia] } })
  await flushPromises()
  return { router, wrapper, pinia }
}

/** me → 401, sau đó các lệnh gọi tiếp theo lấy từ danh sách `rest`. */
function stubFetch(rest: Response[]) {
  const queue = [new Response('{}', { status: 401 }), ...rest]
  const fn = vi.fn<typeof fetch>().mockImplementation(() => Promise.resolve(queue.shift()!))
  vi.stubGlobal('fetch', fn)
  return fn
}

describe('LoginView', () => {
  beforeEach(() => vi.unstubAllGlobals())
  afterEach(() => vi.unstubAllGlobals())

  it('bỏ trống: báo lỗi từng trường, không gửi yêu cầu', async () => {
    const fetchMock = stubFetch([])
    const { wrapper } = await setup()
    await wrapper.find('form').trigger('submit')
    expect(wrapper.text()).toContain('Vui lòng nhập số điện thoại hoặc email.')
    expect(wrapper.text()).toContain('Vui lòng nhập mật khẩu.')
    expect(fetchMock).toHaveBeenCalledTimes(1) // chỉ lần khôi phục phiên
  })

  it('sai thông tin: hiện lỗi chung từ máy chủ, vẫn ở /login', async () => {
    stubFetch([
      new Response(null, { status: 204 }),
      new Response(
        JSON.stringify({ code: 'invalid_credentials', message: 'Thông tin đăng nhập không đúng.' }),
        { status: 422 },
      ),
    ])
    const { wrapper, router } = await setup()
    await wrapper.find('#sora-login-login').setValue('0901234567')
    await wrapper.find('#sora-login-password').setValue('sai')
    await wrapper.find('form').trigger('submit')
    await flushPromises()
    expect(wrapper.find('[data-testid="login-error"]').text()).toBe(
      'Thông tin đăng nhập không đúng.',
    )
    expect(router.currentRoute.value.name).toBe('login')
  })

  it('đúng thông tin: quay lại trang định mở', async () => {
    stubFetch([
      new Response(null, { status: 204 }),
      new Response(JSON.stringify(user), { status: 200 }),
    ])
    const { wrapper, router } = await setup('/login?redirect=/admin')
    await wrapper.find('#sora-login-login').setValue('o@sora.test')
    await wrapper.find('#sora-login-password').setValue('mk')
    await wrapper.find('form').trigger('submit')
    await vi.waitFor(() => expect(router.currentRoute.value.path).toBe('/admin'))
    expect(useAuthStore().user?.name).toBe('Chủ')
  })

  it('nút bị khóa khi đang gửi, tránh gửi trùng', async () => {
    let release!: (r: Response) => void
    const queue: Array<Response | Promise<Response>> = [
      new Response('{}', { status: 401 }),
      new Promise<Response>((resolve) => (release = resolve)),
    ]
    const fn = vi.fn<typeof fetch>().mockImplementation(() => Promise.resolve(queue.shift()!))
    vi.stubGlobal('fetch', fn)
    const { wrapper } = await setup()
    await wrapper.find('#sora-login-login').setValue('a@b.c')
    await wrapper.find('#sora-login-password').setValue('x')
    await wrapper.find('form').trigger('submit')
    await wrapper.find('form').trigger('submit')
    expect(wrapper.find('button[type="submit"]').attributes('disabled')).toBeDefined()
    expect(fn).toHaveBeenCalledTimes(2) // me + csrf, không gửi trùng
    release(new Response(null, { status: 204 }))
  })

  it('nút Đăng xuất trên thanh trên xóa store và về /login', async () => {
    const queue = [
      new Response(JSON.stringify(user), { status: 200 }),
      new Response(null, { status: 204 }),
    ]
    vi.stubGlobal(
      'fetch',
      vi.fn<typeof fetch>().mockImplementation(() => Promise.resolve(queue.shift()!)),
    )
    const { wrapper, router } = await setup('/admin')
    expect(wrapper.find('[data-testid="user-name"]').text()).toBe('Chủ')
    await wrapper.find('[data-testid="logout"]').trigger('click')
    await flushPromises()
    expect(useAuthStore().user).toBeNull()
    expect(router.currentRoute.value.name).toBe('login')
  })
})
