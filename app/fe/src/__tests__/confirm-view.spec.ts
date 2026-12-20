import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import ConfirmView from '@/views/customer/ConfirmView.vue'
import { useCartStore } from '@/stores/cart'
import { useCustomerSessionStore } from '@/stores/customerSession'
import { ApiError } from '@/lib/api'
import * as orders from '@/lib/orders'
import * as menus from '@/lib/customerMenu'
import { fakeCustomerMenu } from './fixtures/menu'

const echoMocks = vi.hoisted(() => {
  const listeners = new Map<string, () => void>()
  const channel = {
    listen(event: string, cb: () => void) {
      listeners.set(event, cb)
      return channel
    },
    stopListening(event: string) {
      listeners.delete(event)
      return channel
    },
  }
  const echo = {
    channel: () => channel,
    disconnect: () => {},
    connector: { pusher: { connection: { state: 'connected', bind: () => {} } } },
  }
  return { echo, listeners }
})
vi.mock('@/lib/echo', () => ({ createEcho: () => echoMocks.echo }))


const sel = { itemId: 101, variantId: null, toppingIds: [], note: '' }

async function mountConfirm() {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/m', name: 'customer-home', component: { template: '<p/>' } }],
  })
  const cart = useCartStore()
  cart.add(sel, 2)
  useCustomerSessionStore().current = {
    branch: { id: 1, code: 'b', name: 'B' },
    table: { id: 1, name: 'T1' },
    session: { token: 'tok', status: 'open' },
    joined: false,
  }
  const w = mount(ConfirmView, {
    global: { plugins: [pinia, router], stubs: { CustomerFooter: { template: '<div><slot /></div>' } } },
  })
  await flushPromises()
  return { w, cart, router }
}

describe('màn xác nhận gửi đơn (H-04)', () => {
  beforeEach(() => {
    localStorage.clear()
    vi.restoreAllMocks()
    vi.spyOn(menus, 'fetchSessionMenu').mockResolvedValue(fakeCustomerMenu)
  })

  it('bấm 2 lần chỉ gửi 1 lần; thành công xóa giỏ và về thực đơn', async () => {
    const { w, cart, router } = await mountConfirm()
    let done!: (v: orders.CreatedOrder) => void
    const spy = vi.spyOn(orders, 'submitOrder').mockReturnValue(new Promise((r) => (done = r)))
    await w.get('[data-test=send]').trigger('click')
    await w.get('[data-test=send]').trigger('click')
    expect(spy).toHaveBeenCalledTimes(1)
    done({ id: 1, status: 'pending', replayed: false })
    await flushPromises()
    expect(cart.lines).toHaveLength(0)
    expect(router.currentRoute.value.name).toBe('customer-home')
  })

  it('lỗi giữ giỏ, thử lại dùng cùng khóa idempotency', async () => {
    const { w, cart } = await mountConfirm()
    const spy = vi
      .spyOn(orders, 'submitOrder')
      .mockRejectedValueOnce(new ApiError(0, 'Mất mạng', { code: 'network_error' }))
      .mockResolvedValueOnce({ id: 1, status: 'pending', replayed: true })
    await w.get('[data-test=send]').trigger('click')
    await flushPromises()
    expect(w.get('[data-test=error]').text()).toBe('Mất mạng')
    expect(cart.lines).toHaveLength(1)
    await w.get('[data-test=send]').trigger('click')
    await flushPromises()
    expect(spy.mock.calls[0]![1]).toBe(spy.mock.calls[1]![1])
    expect(cart.lines).toHaveLength(0)
  })

  it('hết món: báo, bỏ món rồi gửi lại (BR-01)', async () => {
    const { w, cart } = await mountConfirm()
    const spy = vi
      .spyOn(orders, 'submitOrder')
      .mockRejectedValueOnce(new ApiError(422, 'Lỗi', { errors: { line_0: ['sold_out'] } }))
      .mockResolvedValueOnce({ id: 1, status: 'pending', replayed: false })
    await w.get('[data-test=send]').trigger('click')
    await flushPromises()
    expect(w.get('[data-test=issue]').text()).toContain('hết')
    expect(w.get('[data-test=send]').attributes('disabled')).toBeDefined()
    await w.get('[data-test=drop]').trigger('click')
    expect(cart.lines).toHaveLength(0)
    expect(spy).toHaveBeenCalledTimes(1)
  })

  it('đổi giá: đồng ý giá mới rồi gửi lại với giá đó (BR-02)', async () => {
    const { w } = await mountConfirm()
    const spy = vi
      .spyOn(orders, 'submitOrder')
      .mockRejectedValueOnce(new ApiError(422, 'Lỗi', { errors: { line_0: ['price_changed:50000:60000'] } }))
      .mockResolvedValueOnce({ id: 1, status: 'pending', replayed: false })
    await w.get('[data-test=send]').trigger('click')
    await flushPromises()
    await w.get('[data-test=accept]').trigger('click')
    expect(w.get('[data-test=sum]').text()).toContain('120')
    await w.get('[data-test=send]').trigger('click')
    await flushPromises()
    expect(spy).toHaveBeenCalledTimes(2)
    expect(Object.values(spy.mock.calls[1]![3]!)).toEqual([60000])
  })

  it('đổi giá realtime: tổng tiền cập nhật, báo khách và gửi đúng giá đang hiển thị (BR-02)', async () => {
    const { w, cart } = await mountConfirm()
    const next = structuredClone(fakeCustomerMenu)
    next.categories[0]!.items[0]!.price = 50000
    vi.mocked(menus.fetchSessionMenu).mockResolvedValue(next)
    echoMocks.listeners.get('.MenuChanged')!()
    await flushPromises()
    expect(w.get('[data-test=sum]').text()).toBe('100.000 đ')
    expect(w.find('[data-test=updated]').exists()).toBe(true)

    const key = cart.lines[0]!.key
    const spy = vi.spyOn(orders, 'submitOrder').mockResolvedValue({ id: 1, status: 'pending', replayed: false })
    await w.get('[data-test=send]').trigger('click')
    await flushPromises()
    expect(spy.mock.calls[0]![3]).toEqual({ [key]: 50000 })
  })
})
