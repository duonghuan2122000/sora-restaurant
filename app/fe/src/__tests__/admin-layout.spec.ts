import { describe, expect, it, vi } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { createPinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { routes } from '@/router'
import AdminLayout from '@/components/admin/AdminLayout.vue'

// P-08: OwnItemNotifications mở kênh `user.{id}`; không cần Echo thật trong test giao diện.
vi.mock('@/lib/echo', () => import('./fixtures/echo'))

async function setup(path = '/admin') {
  const router = createRouter({ history: createMemoryHistory(), routes })
  await router.push(path)
  await router.isReady()
  const wrapper = mount(
    { template: '<RouterView />' },
    {
      global: { plugins: [router, createPinia()] },
    },
  )
  await flushPromises()
  return { router, wrapper }
}

describe('AdminLayout', () => {
  it('hiển thị khung với mục Tổng quan nổi bật và mục chưa có route bị mờ', async () => {
    const { wrapper } = await setup()
    expect(wrapper.findComponent(AdminLayout).exists()).toBe(true)
    const active = wrapper.find('.sora-admin__link--active')
    expect(active.text()).toContain('Tổng quan')
    expect(active.attributes('aria-current')).toBe('page')
    // Mục "Bàn" (D-05), "Báo cáo" (R-02) và "Đơn chờ xác nhận" (S-02) đã có route nên không còn mờ.
    expect(wrapper.findAll('.sora-admin__link--disabled').length).toBe(1)
  })

  it('mở thanh bên bằng nút menu, đóng bằng lớp phủ và Esc', async () => {
    const { wrapper } = await setup()
    const sidebar = () => wrapper.find('.sora-admin__sidebar')
    expect(sidebar().classes()).not.toContain('sora-admin__sidebar--open')
    await wrapper.find('.sora-admin__toggle').trigger('click')
    expect(sidebar().classes()).toContain('sora-admin__sidebar--open')
    await wrapper.find('[data-testid="overlay"]').trigger('click')
    expect(sidebar().classes()).not.toContain('sora-admin__sidebar--open')
    await wrapper.find('.sora-admin__toggle').trigger('click')
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
    await flushPromises()
    expect(sidebar().classes()).not.toContain('sora-admin__sidebar--open')
  })

  it('có nút đổi giao diện trên thanh trên', async () => {
    const { wrapper } = await setup()
    expect(wrapper.find('.sora-admin__topbar .sora-theme-toggle').exists()).toBe(true)
  })
})
