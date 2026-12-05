import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { createPinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import KdsLayout from '@/layouts/KdsLayout.vue'
import { routes } from '@/router'

describe('KdsLayout', () => {
  it('ép lớp dark và hiển thị nội dung slot', () => {
    const w = mount(KdsLayout, {
      slots: { default: '<p id="x">nội dung</p>' },
      global: { plugins: [createPinia()] },
    })
    expect(w.classes()).toContain('dark')
    expect(w.find('#x').exists()).toBe(true)
  })

  it('/kds dùng KdsLayout làm route cha', async () => {
    const router = createRouter({ history: createMemoryHistory(), routes })
    await router.push('/kds')
    expect(router.currentRoute.value.name).toBe('kds-home')
    expect(router.currentRoute.value.matched.length).toBe(2)
  })
})
