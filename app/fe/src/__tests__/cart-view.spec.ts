import { beforeEach, describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import CartView from '@/views/customer/CartView.vue'
import { useCartStore } from '@/stores/cart'

const sel = { itemId: 101, variantId: null, toppingIds: [], note: '' }

function mountCart() {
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
  const w = mount(CartView, {
    global: {
      plugins: [pinia, router],
      stubs: { CustomerFooter: { template: '<div><slot /></div>' } },
    },
  })
  return { w, cart }
}

describe('màn giỏ hàng (F-12)', () => {
  beforeEach(() => localStorage.clear())

  it('giỏ trống hiện thông báo', () => {
    const { w } = mountCart()
    expect(w.text()).toContain('Giỏ hàng đang trống')
  })

  it('hiện dòng, tổng, tăng/giảm/xóa', async () => {
    const { w, cart } = mountCart()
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
    const { w, cart } = mountCart()
    cart.add(sel)
    await w.vm.$nextTick()
    const input = w.get('input')
    await input.setValue('ít cay')
    await input.trigger('change')
    expect(cart.lines[0]!.note).toBe('ít cay')
  })

  it('setNote gộp dòng khi trùng khóa', () => {
    const { cart } = mountCart()
    cart.add(sel)
    cart.add({ ...sel, note: 'a' }, 2)
    cart.setNote(cart.lines[1]!.key, '')
    expect(cart.lines).toHaveLength(1)
    expect(cart.count).toBe(3)
  })
})
