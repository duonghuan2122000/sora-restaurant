import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import CartView from '@/views/customer/CartView.vue'
import * as menus from '@/lib/customerMenu'
import { useCartStore } from '@/stores/cart'
import { useCustomerSessionStore } from '@/stores/customerSession'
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

async function mountCart() {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/m', name: 'customer-home', component: { template: '<p/>' } },
      { path: '/m/confirm', name: 'customer-confirm', component: { template: '<p/>' } },
    ],
  })
  const cart = useCartStore()
  useCustomerSessionStore().current = {
    branch: { id: 1, code: 'b', name: 'B' },
    table: { id: 1, name: 'T1' },
    session: { token: 'tok', status: 'open' },
    joined: false,
  }
  const w = mount(CartView, {
    global: {
      plugins: [pinia, router],
      stubs: { CustomerFooter: { template: '<div><slot /></div>' } },
    },
  })
  await flushPromises()
  return { w, cart }
}

describe('màn giỏ hàng (F-12)', () => {
  beforeEach(() => {
    localStorage.clear()
    vi.restoreAllMocks()
    vi.spyOn(menus, 'fetchSessionMenu').mockResolvedValue(fakeCustomerMenu)
  })

  it('giỏ trống hiện thông báo', async () => {
    const { w } = await mountCart()
    expect(w.text()).toContain('Giỏ hàng đang trống')
  })

  it('hiện dòng, tổng, tăng/giảm/xóa', async () => {
    const { w, cart } = await mountCart()
    cart.add(sel, 2)
    cart.add({ ...sel, itemId: 201 })
    await w.vm.$nextTick()
    expect(w.findAll('[data-test=cart-row]')).toHaveLength(2)
    expect(w.get('[data-test=sum]').text()).toBe('149.000 đ')
    await w.get('[aria-label=Tăng]').trigger('click')
    expect(w.get('[data-test=qty]').text()).toBe('3')
    await w.get('[aria-label=Xóa]').trigger('click')
    expect(w.findAll('[data-test=cart-row]')).toHaveLength(1)
    await w.get('[aria-label=Giảm]').trigger('click')
    expect(w.text()).toContain('Giỏ hàng đang trống')
  })

  it('sửa ghi chú cập nhật store', async () => {
    const { w, cart } = await mountCart()
    cart.add(sel)
    await w.vm.$nextTick()
    const input = w.get('input')
    await input.setValue('ít cay')
    await input.trigger('change')
    expect(cart.lines[0]!.note).toBe('ít cay')
  })

  it('setNote gộp dòng khi trùng khóa', async () => {
    const { cart } = await mountCart()
    cart.add(sel)
    cart.add({ ...sel, note: 'a' }, 2)
    cart.setNote(cart.lines[1]!.key, '')
    expect(cart.lines).toHaveLength(1)
    expect(cart.count).toBe(3)
  })

  it('hết món giữa chừng: báo ngay trên giỏ (BR-01)', async () => {
    const { w, cart } = await mountCart()
    cart.add(sel)
    await w.vm.$nextTick()
    expect(w.find('[data-test=problem]').exists()).toBe(false)

    const next = structuredClone(fakeCustomerMenu)
    next.categories[0]!.items[0]!.sold_out = true
    vi.mocked(menus.fetchSessionMenu).mockResolvedValue(next)
    echoMocks.listeners.get('.MenuChanged')!()
    await flushPromises()
    expect(w.get('[data-test=problem]').text()).toBe('Món vừa hết')

    w.unmount()
    expect(echoMocks.listeners.has('.MenuChanged')).toBe(false)
  })
})
