import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { ApiError } from '@/lib/api'
import ScanView from '@/views/customer/ScanView.vue'
import { scanErrorMessage, useCustomerSessionStore } from '@/stores/customerSession'

const apiMock = vi.hoisted(() => vi.fn<(...a: unknown[]) => Promise<unknown>>())
vi.mock('@/lib/api', async (orig) => ({
  ...(await orig<typeof import('@/lib/api')>()),
  api: apiMock,
}))

const result = {
  branch: { id: 1, code: 'sora-q1', name: 'Sora Quận 1' },
  table: { id: 10, name: 'B01' },
  session: { token: 'abc', status: 'open' },
  joined: false,
}

async function mountScan() {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/m', name: 'customer-home', component: { template: '<p>home</p>' } },
      { path: '/m/t/:token', component: ScanView },
    ],
  })
  await router.push('/m/t/tok en')
  const w = mount(ScanView, { global: { plugins: [pinia, router] } })
  await flushPromises()
  return { w, router, pinia }
}

describe('quét QR ở FE (F-03)', () => {
  beforeEach(() => {
    apiMock.mockReset()
    sessionStorage.clear()
  })

  it('thành công: gọi API, lưu phiên, chuyển về /m', async () => {
    apiMock.mockResolvedValue(result)
    const { router } = await mountScan()
    expect(apiMock).toHaveBeenCalledWith('/customer/scan/tok%20en', { method: 'POST' })
    expect(router.currentRoute.value.name).toBe('customer-home')
    expect(JSON.parse(sessionStorage.getItem('sora-customer-session')!).session.token).toBe('abc')
    expect(useCustomerSessionStore().current?.table.name).toBe('B01')
  })

  it.each([
    ['invalid_qr_token', 404, 'Mã QR không hợp lệ'],
    ['table_inactive', 409, 'chưa mở phục vụ'],
    ['branch_unavailable', 409, 'tạm nghỉ'],
  ])('lỗi %s hiện thông báo riêng và nút thử lại', async (code, status, text) => {
    apiMock.mockRejectedValue(new ApiError(status, 'x', { code }))
    const { w, router } = await mountScan()
    expect(w.find('[role=alert]').text()).toContain(text)
    expect(router.currentRoute.value.path).toContain('/m/t/')
    apiMock.mockResolvedValue(result)
    await w.find('button').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('customer-home')
  })

  it('lỗi lạ dùng thông báo của API; không phải ApiError dùng thông báo chung', () => {
    expect(scanErrorMessage(new ApiError(500, 'Sự cố', { code: 'zzz' }))).toBe('Sự cố')
    expect(scanErrorMessage(new Error('x'))).toContain('thử lại')
  })

  it('chi nhánh tạm nghỉ: hiện trang "tạm nghỉ" cho khách (B-09)', async () => {
    apiMock.mockRejectedValue(new ApiError(403, 'x', { code: 'branch_unavailable' }))
    const { w } = await mountScan()
    expect(w.find('h1').text()).toBe('Quán đang tạm nghỉ')
    expect(w.text()).toContain(scanErrorMessage(new ApiError(403, 'x', { code: 'branch_unavailable' })))
  })
})
