import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'

const echoMocks = vi.hoisted(() => {
  type Listen = (event: string, cb: (p: unknown) => void) => void
  const listeners = new Map<string, (p: unknown) => void>()
  const state = { fn: null as null | ((s: { current: string }) => void) }
  const channel = {
    listen: vi.fn<Listen>((event, cb) => {
      listeners.set(event, cb)
    }),
    stopListening: vi.fn<(event: string) => void>(),
  }
  const echo = {
    channel: vi.fn<(name: string) => typeof channel>(() => channel),
    leaveChannel: vi.fn<(name: string) => void>(),
    disconnect: vi.fn<() => void>(),
    connector: {
      pusher: {
        connection: {
          state: 'connected',
          bind: vi.fn<(event: string, cb: (s: { current: string }) => void) => void>((_, cb) => {
            state.fn = cb
          }),
        },
      },
    },
  }
  return { echo, channel, listeners, state }
})
vi.mock('@/lib/echo', () => ({ createEcho: () => echoMocks.echo }))

import OrdersView from '@/views/customer/OrdersView.vue'
import { useCustomerSessionStore } from '@/stores/customerSession'
import * as orders from '@/lib/orders'
import { ApiError } from '@/lib/api'

const item = { id: 1, name: 'Phở', unit_price: 50000, qty: 1, note: null, line_total: 50000, cancel_reason: null }

// Tháo mọi view đã mount sau mỗi test để watcher/kênh Echo không rò rỉ sang test sau.
const mounted: { unmount: () => void }[] = []
afterEach(() => mounted.splice(0).forEach((w) => w.unmount()))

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
  mounted.push(w)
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
    mounted.push(w)
    await flushPromises()
    expect(w.find('[data-test="thanks"]').exists()).toBe(true)
  })
})

describe('khách tự hủy món Chờ xác nhận (H-08)', () => {
  beforeEach(() => vi.restoreAllMocks())

  function mountWithSession() {
    const pinia = createPinia()
    setActivePinia(pinia)
    useCustomerSessionStore().current = {
      branch: { id: 1, code: 'b', name: 'B' },
      table: { id: 1, name: 'T1' },
      session: { token: 'tok', status: 'open' },
      joined: false,
    }
    const w = mount(OrdersView, { global: { plugins: [pinia] } })
    mounted.push(w)
    return w
  }

  const res = (items: object[], total: number): orders.SessionOrders => ({
    session: { status: 'open' },
    total,
    batches: [{ id: 1, status: 'pending', created_at: '', items: items as orders.SessionOrders['batches'][0]['items'] }],
  })

  it('chỉ hiện nút Hủy với món Chờ xác nhận; bấm hủy gọi API rồi tải lại', async () => {
    const fetchSpy = vi
      .spyOn(orders, 'fetchSessionOrders')
      .mockResolvedValueOnce(res([{ ...item, status: 'pending' }, { ...item, id: 2, status: 'cooking' }], 100000))
      .mockResolvedValueOnce(
        res(
          [
            { ...item, status: 'cancelled', cancel_reason: 'Khách tự hủy' },
            { ...item, id: 2, status: 'cooking' },
          ],
          50000,
        ),
      )
    const cancelSpy = vi
      .spyOn(orders, 'cancelOrderItem')
      .mockResolvedValue({ id: 1, status: 'cancelled', cancel_reason: 'Khách tự hủy' })

    const w = mountWithSession()
    await flushPromises()
    const buttons = w.findAll('[data-test="cancel"]')
    expect(buttons).toHaveLength(1)

    await buttons[0]!.trigger('click')
    await flushPromises()

    expect(cancelSpy).toHaveBeenCalledWith('tok', 1)
    expect(fetchSpy).toHaveBeenCalledTimes(2)
    expect(w.find('[data-test="notice"]').exists()).toBe(true)
    expect(w.findAll('[data-test="status"]').map((e) => e.text())).toEqual(['Đã hủy', 'Đang làm'])
    expect(w.find('[data-test="total"]').text()).toContain('50.000')
    expect(w.find('[data-test="cancel"]').exists()).toBe(false)
  })

  it('bị từ chối khi món vừa được xác nhận: hiện lỗi và tải lại trạng thái thật', async () => {
    vi.spyOn(orders, 'fetchSessionOrders')
      .mockResolvedValueOnce(res([{ ...item, status: 'pending' }], 50000))
      .mockResolvedValueOnce(res([{ ...item, status: 'cooking' }], 50000))
    vi.spyOn(orders, 'cancelOrderItem').mockRejectedValue(
      new ApiError(409, 'Món đã được xác nhận, không tự hủy được; vui lòng gọi nhân viên.', {
        code: 'item_not_cancellable',
      }),
    )

    const w = mountWithSession()
    await flushPromises()
    await w.find('[data-test="cancel"]').trigger('click')
    await flushPromises()

    expect(w.find('[data-test="action-error"]').text()).toContain('không tự hủy được')
    expect(w.find('[data-test="cancel"]').exists()).toBe(false)
    expect(w.find('[data-test="status"]').text()).toBe('Đang làm')
  })
})

describe('cập nhật trạng thái món realtime (RT-06)', () => {
  const res = (items: object[], total: number): orders.SessionOrders => ({
    session: { status: 'open' },
    total,
    batches: [{ id: 1, status: 'pending', created_at: '', items: items as orders.SessionOrders['batches'][0]['items'] }],
  })

  beforeEach(() => {
    vi.restoreAllMocks()
    echoMocks.listeners.clear()
    echoMocks.echo.channel.mockClear()
    echoMocks.echo.leaveChannel.mockClear()
  })

  it('nghe kênh session.{token}, cập nhật trạng thái, nút Hủy và tổng; sự kiện lặp không trừ tổng hai lần', async () => {
    const w = await mountView(
      res(
        [
          { ...item, id: 1, status: 'pending', line_total: 50000 },
          { ...item, id: 2, status: 'pending', line_total: 30000 },
        ],
        80000,
      ),
    )
    expect(echoMocks.echo.channel).toHaveBeenCalledWith('session.tok')
    const handler = echoMocks.listeners.get('.OrderItemStatusChanged')
    expect(handler).toBeTruthy()

    handler!({ item_id: 1, batch_id: 1, status: 'cooking', cancel_reason: null })
    await nextTick()
    expect(w.findAll('[data-test="status"]').map((e) => e.text())).toEqual(['Đang làm', 'Chờ xác nhận'])
    expect(w.findAll('[data-test="cancel"]')).toHaveLength(1)

    handler!({ item_id: 2, batch_id: 1, status: 'cancelled', cancel_reason: 'Hết món' })
    await nextTick()
    expect(w.findAll('[data-test="status"]').map((e) => e.text())).toEqual(['Đang làm', 'Đã hủy'])
    expect(w.text()).toContain('Hết món')
    expect(w.find('[data-test="total"]').text()).toContain('50.000')
    expect(w.findAll('[data-test="cancel"]')).toHaveLength(0)

    // Sự kiện lặp lại không trừ tổng lần nữa.
    handler!({ item_id: 2, batch_id: 1, status: 'cancelled', cancel_reason: 'Hết món' })
    await nextTick()
    expect(w.find('[data-test="total"]').text()).toContain('50.000')
  })

  it('bỏ qua món lạ hoặc phiên đã đóng, rời kênh khi unmount', async () => {
    const w = await mountView(res([{ ...item, status: 'cooking' }], 50000))
    const handler = echoMocks.listeners.get('.OrderItemStatusChanged')!
    handler({ item_id: 999, batch_id: 1, status: 'cancelled', cancel_reason: null })
    await nextTick()
    expect(w.find('[data-test="status"]').text()).toBe('Đang làm')
    expect(w.find('[data-test="total"]').text()).toContain('50.000')

    w.unmount()
    expect(echoMocks.channel.stopListening).toHaveBeenCalledWith('.OrderItemStatusChanged')
  })

  it('mất kết nối hiện "Mất kết nối", nối lại thì tự tải lại đơn (BR-12)', async () => {
    const fetchSpy = vi
      .spyOn(orders, 'fetchSessionOrders')
      .mockResolvedValue(res([{ ...item, status: 'cooking' }], 50000))
    const pinia = createPinia()
    setActivePinia(pinia)
    useCustomerSessionStore().current = {
      branch: { id: 1, code: 'b', name: 'B' },
      table: { id: 1, name: 'T1' },
      session: { token: 'tok', status: 'open' },
      joined: false,
    }
    const w = mount(OrdersView, { global: { plugins: [pinia] } })
    await flushPromises()
    expect(fetchSpy).toHaveBeenCalledTimes(1)

    echoMocks.state.fn!({ current: 'unavailable' })
    await nextTick()
    expect(w.text()).toContain('Mất kết nối')

    echoMocks.state.fn!({ current: 'connected' })
    await nextTick()
    await flushPromises()
    expect(fetchSpy).toHaveBeenCalledTimes(2)
    expect(w.text()).not.toContain('Mất kết nối')
    w.unmount()
  })
})
