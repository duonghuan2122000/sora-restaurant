import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'

const echoMocks = vi.hoisted(() => {
  const listeners = new Map<string, (p?: unknown) => void>()
  const channel = {
    listen(event: string, cb: (p?: unknown) => void) {
      listeners.set(event, cb)
      return channel
    },
  }
  const echo = {
    channel: vi.fn<(name: string) => typeof channel>(() => channel),
    leaveChannel: vi.fn<(name: string) => void>(),
    disconnect: vi.fn<() => void>(),
    connector: { pusher: { connection: { state: 'connected', bind: () => {} } } },
  }
  return { echo, listeners }
})
vi.mock('@/lib/echo', () => ({ createEcho: () => echoMocks.echo }))

import CustomerLayout from '@/layouts/CustomerLayout.vue'
import * as orders from '@/lib/orders'
import { useCustomerSessionStore } from '@/stores/customerSession'

const page = { template: '<p data-test="page">trang</p>' }
const mounted: { unmount: () => void }[] = []
afterEach(() => mounted.splice(0).forEach((w) => w.unmount()))
beforeEach(() => {
  vi.restoreAllMocks()
  echoMocks.listeners.clear()
  sessionStorage.clear()
})

async function mountLayout(
  server: Partial<orders.SessionOrders['session']> = {},
  path = '/m/orders',
) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const store = useCustomerSessionStore()
  store.current = {
    branch: { id: 1, code: 'b', name: 'B' },
    table: { id: 1, name: 'B01' },
    session: { token: 'tok', status: 'open' },
    joined: false,
  }
  vi.spyOn(orders, 'fetchSessionOrders').mockResolvedValue({
    session: { status: 'open', table_id: 1, table_name: 'B01', merged_table_ids: [], ...server },
    batches: [],
    total: 0,
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/m/orders', name: 'customer-orders', component: page },
      { path: '/m/t/x', name: 'customer-scan', component: page },
    ],
  })
  router.push(path)
  await router.isReady()
  const w = mount(CustomerLayout, { global: { plugins: [pinia, router] } })
  mounted.push(w)
  await flushPromises()
  return { w, store, router }
}

describe('kênh phiên: đóng bàn, chuyển bàn (RT-07)', () => {
  it('đóng bàn: hiện "Cảm ơn quý khách", nhớ qua tải lại, quét QR mới vẫn vào được', async () => {
    const { w, router } = await mountLayout()
    expect(echoMocks.echo.channel).toHaveBeenCalledWith('session.tok')
    echoMocks.listeners.get('.TableSessionClosed')!()
    await flushPromises()
    expect(w.find('[data-test="session-closed"]').exists()).toBe(true)
    expect(w.find('[data-test="page"]').exists()).toBe(false)
    expect(sessionStorage.getItem('sora-customer-session')).toContain('"status":"closed"')
    await router.push('/m/t/x')
    await flushPromises()
    expect(w.find('[data-test="page"]').exists()).toBe(true)
  })

  it('chuyển bàn: đổi tên bàn và báo khách; khách ở bàn khác của phiên gộp không đổi', async () => {
    const { w, store } = await mountLayout()
    const moved = echoMocks.listeners.get('.TableSessionMoved')!
    moved({ from_table_id: 9, table_id: 2, table_name: 'B02' })
    await flushPromises()
    expect(store.current!.table.name).toBe('B01')
    moved({ from_table_id: 1, table_id: 2, table_name: 'B02' })
    await flushPromises()
    expect(store.current!.table).toEqual({ id: 2, name: 'B02' })
    expect(w.find('[data-test="session-moved"]').text()).toContain('B02')
  })

  it('tải lại trang bù sự kiện đã lỡ (chuyển bàn, đóng bàn)', async () => {
    const a = await mountLayout({ table_id: 3, table_name: 'B03' })
    expect(a.store.current!.table.name).toBe('B03')
    const merged = await mountLayout({ table_id: 3, table_name: 'B03', merged_table_ids: [1] })
    expect(merged.store.current!.table.name).toBe('B01')
    const c = await mountLayout({ status: 'closed' })
    expect(c.w.find('[data-test="session-closed"]').exists()).toBe(true)
  })
})
