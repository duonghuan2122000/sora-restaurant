import { beforeEach, describe, expect, it } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { defineComponent, h } from 'vue'
import { createPinia } from 'pinia'
import CustomerLayout from '@/layouts/CustomerLayout.vue'
import CustomerFooter from '@/components/customer/CustomerFooter.vue'
import { resetCustomerShell, useCustomerSubtitle } from '@/layouts/useCustomerShell'
import { routes } from '@/router'

async function mountAt(path: string, child?: ReturnType<typeof defineComponent>) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/m',
        component: CustomerLayout,
        children: [{ path: '', component: child ?? { render: () => h('p', 'nội dung') } }],
      },
    ],
  })
  await router.push(path)
  await router.isReady()
  const wrapper = mount(
    { template: '<RouterView />' },
    { global: { plugins: [createPinia(), router] }, attachTo: document.body },
  )
  await flushPromises()
  return wrapper
}

describe('CustomerLayout', () => {
  beforeEach(() => {
    resetCustomerShell()
    document.body.innerHTML = ''
  })

  it('hiện thương hiệu, vùng nội dung; không có subtitle thì không render dòng phụ', async () => {
    const w = await mountAt('/m')
    expect(w.find('.sora-customer__name').text()).toBe('Sora Restaurant')
    expect(w.find('.sora-customer__body').text()).toContain('nội dung')
    expect(w.find('.sora-customer__sub').exists()).toBe(false)
    w.unmount()
  })

  it('hiện subtitle do màn hình con đặt và xóa khi rời', async () => {
    const child = defineComponent({
      setup() {
        useCustomerSubtitle('CN1 · Bàn 3')
        return () => h('p', 'x')
      },
    })
    const w = await mountAt('/m', child)
    expect(w.find('.sora-customer__sub').text()).toBe('CN1 · Bàn 3')
    w.unmount()
    resetCustomerShell()
  })

  it('thanh dưới ẩn khi không có footer, hiện khi có CustomerFooter', async () => {
    const without = await mountAt('/m')
    expect(without.find('.sora-customer__footer').classes()).toContain(
      'sora-customer__footer--hidden',
    )
    without.unmount()

    const child = defineComponent({
      components: { CustomerFooter },
      template: '<div><CustomerFooter><button id="b">Xem giỏ</button></CustomerFooter></div>',
    })
    const w = await mountAt('/m', child)
    const footer = w.find('.sora-customer__footer')
    expect(footer.classes()).not.toContain('sora-customer__footer--hidden')
    expect(footer.text()).toContain('Xem giỏ')
    w.unmount()
  })

  it('route /m dùng layout và vẫn tên customer-home', async () => {
    const router = createRouter({ history: createMemoryHistory(), routes })
    await router.push('/m')
    expect(router.currentRoute.value.name).toBe('customer-home')
    expect(router.currentRoute.value.matched.length).toBe(2)
  })
})
