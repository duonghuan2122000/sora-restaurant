import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import OrdersView from '@/views/customer/OrdersView.vue'
import { useCustomerSessionStore } from '@/stores/customerSession'
import * as orders from '@/lib/orders'
import { ApiError } from '@/lib/api'

const item = { id: 1, name: 'Phở', unit_price: 50000, qty: 1, note: null, line_total: 50000, cancel_reason: null }

async function mountView(res: orders.SessionOrders) {
  const pinia = createPinia()
  setActivePinia(pinia)
  useCustomerSessionStore().current = {
    branch: { id: 1, code: 'b', name: 'B' },
    table: { id: 1, name: 'T1' },
    session: { token: 'tok', status: 'open' },
    joined: false,
  }
  vi.spyOn(orders, 'fetchSessionOrders').mockResolvedValue(res)
  const w = mount(OrdersView, { global: { plugins: [pinia] } })
  await flushPromises()
  return w
}

describe('trang Đơn của bàn (H-07)', () => {
  beforeEach(() => vi.restoreAllMocks())

  it('hiện trạng thái từng món và tổng tham khảo', async () => {
    const w = await mountView({
      session: { status: 'open' },
      total: 50000,
      batches: [
        {
          id: 1,
          status: 'open',
          created_at: '',
          items: [
            { ...item, status: 'cooking' },
            { ...item, id: 2, status: 'cancelled', cancel_reason: 'Hết món' },
          ],
        },
      ],
    })
    const st = w.findAll('[data-test="status"]').map((e) => e.text())
    expect(st).toEqual(['Đang làm', 'Đã hủy'])
    expect(w.find('[data-test="total"]').text()).toContain('50.000')
  })

  it('chưa có đơn thì báo trống', async () => {
    const w = await mountView({ session: { status: 'open' }, total: 0, batches: [] })
    expect(w.find('[data-test="empty"]').exists()).toBe(true)
  })

  it('phiên đã đóng (status closed) hiện trang cảm ơn (BR-06)', async () => {
    const w = await mountView({ session: { status: 'closed' }, total: 0, batches: [] })
    expect(w.find('[data-test="thanks"]').exists()).toBe(true)
    expect(w.find('[data-test="empty"]').exists()).toBe(false)
  })

  it('API trả 409 session_closed cũng hiện trang cảm ơn', async () => {
    const pinia = createPinia()
    setActivePinia(pinia)
    useCustomerSessionStore().current = {
      branch: { id: 1, code: 'b', name: 'B' },
      table: { id: 1, name: 'T1' },
      session: { token: 'tok', status: 'open' },
      joined: false,
    }
    vi.spyOn(orders, 'fetchSessionOrders').mockRejectedValue(
      new ApiError(409, 'Phiên đã đóng.', { code: 'session_closed' }),
    )
    const w = mount(OrdersView, { global: { plugins: [pinia] } })
    await flushPromises()
    expect(w.find('[data-test="thanks"]').exists()).toBe(true)
  })
})
