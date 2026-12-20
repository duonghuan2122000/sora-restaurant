import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import SessionOrderView from '@/views/admin/SessionOrderView.vue'
import { ApiError } from '@/lib/api'
import * as menuLib from '@/lib/customerMenu'
import * as ordersLib from '@/lib/tableOrders'
import { useAuthStore } from '@/stores/auth'
import { useCartStore } from '@/stores/cart'
import { fakeCustomerMenu } from './fixtures/menu'

vi.mock('@/lib/customerMenu', async (orig) => {
  const actual = await orig<typeof import('@/lib/customerMenu')>()
  return { ...actual, fetchBranchMenu: vi.fn<typeof actual.fetchBranchMenu>() }
})
vi.mock('@/lib/tableOrders', () => ({
  submitStaffOrder: vi.fn<() => Promise<{ id: number; status: string; replayed: boolean }>>(),
}))

const sel = { itemId: 101, variantId: null, toppingIds: [], note: '' }

const branchMenu: menuLib.BranchMenu = {
  branch: { id: 2, code: 'q1', name: 'Q1' },
  categories: fakeCustomerMenu.categories,
}

async function mountView(withBranch = true) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/admin/sessions/:id/order',
        name: 'admin-session-order',
        component: SessionOrderView,
      },
      { path: '/admin/table-map', name: 'admin-table-map', component: { template: '<p/>' } },
    ],
  })
  const auth = useAuthStore()
  if (withBranch) {
    auth.user = {
      id: 1, name: 'NV', email: null, phone: null, role: 'staff',
      branches: [{ id: 2, code: 'q1', name: 'Q1', station: null }],
    }
  }
  await router.push({ name: 'admin-session-order', params: { id: 10 } })
  await router.isReady()
  const w = mount(SessionOrderView, { global: { plugins: [pinia, router] } })
  return { w, router }
}

describe('màn thêm món hộ khách (S-15)', () => {
  beforeEach(() => {
    localStorage.clear()
    vi.clearAllMocks()
    vi.mocked(menuLib.fetchBranchMenu).mockResolvedValue(branchMenu)
  })

  it('chưa chọn chi nhánh thì nhắc chọn, không gọi menu', async () => {
    const { w } = await mountView(false)
    await flushPromises()
    expect(w.get('[data-testid="no-branch"]').text()).toContain('chọn chi nhánh')
    expect(menuLib.fetchBranchMenu).not.toHaveBeenCalled()
  })

  it('hiện menu, giỏ dùng chung store F, gửi thành công thì xóa giỏ và báo đã gửi', async () => {
    vi.mocked(ordersLib.submitStaffOrder).mockResolvedValue({ id: 5, status: 'pending', replayed: false })
    const { w } = await mountView()
    await flushPromises()
    expect(w.text()).toContain('Gỏi cuốn tôm thịt')
    expect(menuLib.fetchBranchMenu).toHaveBeenCalledWith('q1')

    const cart = useCartStore()
    cart.add(sel, 2)
    await w.vm.$nextTick()
    expect(w.findAll('[data-test="order-row"]')).toHaveLength(1)
    expect(w.get('[data-test="sum"]').text()).toBe('90.000 đ')

    await w.get('[data-test="send"]').trigger('click')
    await flushPromises()
    expect(ordersLib.submitStaffOrder).toHaveBeenCalledTimes(1)
    const [branchId, sessionId, , lines] = vi.mocked(ordersLib.submitStaffOrder).mock.calls[0]!
    expect(branchId).toBe(2)
    expect(sessionId).toBe(10)
    expect(lines).toHaveLength(1)
    expect(cart.lines).toHaveLength(0)
    expect(w.get('[data-test="sent"]').text()).toContain('Đã gửi món hộ khách')
  })

  it('lỗi 422 theo dòng: giữ giỏ, báo món hết, bỏ món rồi mới gửi lại được', async () => {
    vi.mocked(ordersLib.submitStaffOrder).mockRejectedValueOnce(
      new ApiError(422, 'Lỗi', { errors: { line_0: ['sold_out'] } }),
    )
    const { w } = await mountView()
    await flushPromises()
    const cart = useCartStore()
    cart.add(sel, 1)
    await w.vm.$nextTick()
    await w.get('[data-test="send"]').trigger('click')
    await flushPromises()
    expect(w.get('[data-test="issue"]').text()).toContain('hết')
    expect(cart.lines).toHaveLength(1)
    expect(w.get('[data-test="send"]').attributes('disabled')).toBeDefined()
    await w.get('[data-test="drop"]').trigger('click')
    expect(cart.lines).toHaveLength(0)
  })

  it('lỗi 409 phiên đã đóng hiện thông báo từ server và giữ giỏ', async () => {
    vi.mocked(ordersLib.submitStaffOrder).mockRejectedValueOnce(
      new ApiError(409, 'Phiên đã đóng, không gửi được món.', { code: 'session_closed' }),
    )
    const { w } = await mountView()
    await flushPromises()
    useCartStore().add(sel, 1)
    await w.vm.$nextTick()
    await w.get('[data-test="send"]').trigger('click')
    await flushPromises()
    expect(w.get('[data-test="error"]').text()).toContain('Phiên đã đóng')
    expect(useCartStore().lines).toHaveLength(1)
  })
})
