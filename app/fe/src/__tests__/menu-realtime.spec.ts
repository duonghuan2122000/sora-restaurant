import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'

const echoMocks = vi.hoisted(() => {
  const listeners = new Map<string, () => void>()
  const channel = {
    listen(event: string, cb: () => void) {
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

import { ApiError } from '@/lib/api'
import * as menus from '@/lib/customerMenu'
import BranchMenuView from '@/views/customer/BranchMenuView.vue'

const menu = (price: number, sold_out = false): menus.BranchMenu => ({
  branch: { id: 7, code: 'q1', name: 'Sora Q1' },
  categories: [
    {
      id: 1,
      name: 'Món chính',
      items: [
        {
          id: 1,
          category_id: 1,
          name: 'Phở',
          price,
          compare_price: null,
          station: 'bep',
          sold_out,
        },
      ],
    },
  ],
})

async function mountView() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/m/b/:branchCode', component: BranchMenuView }],
  })
  router.push('/m/b/q1')
  await router.isReady()
  setActivePinia(createPinia())
  const w = mount(BranchMenuView, { global: { plugins: [router] } })
  await flushPromises()
  return w
}

beforeEach(() => {
  vi.restoreAllMocks()
  vi.clearAllMocks()
  echoMocks.listeners.clear()
})

describe('menu khách cập nhật ngay (RT-08, BR-01)', () => {
  it('đổi giá, hết món: tải lại ngầm, giữ ô tìm; rời trang thì rời kênh', async () => {
    const fetch = vi.spyOn(menus, 'fetchBranchMenu').mockResolvedValue(menu(50000))
    const w = await mountView()
    expect(echoMocks.echo.channel).toHaveBeenCalledWith('branch.7.menu')
    await w.find('input[type="search"]').setValue('pho')

    fetch.mockResolvedValue(menu(65000, true))
    echoMocks.listeners.get('.MenuChanged')!()
    await flushPromises()
    expect(w.text()).toContain('65.000')
    expect(w.text()).toContain('Tạm hết')
    expect((w.find('input[type="search"]').element as HTMLInputElement).value).toBe('pho')

    w.unmount()
    expect(echoMocks.echo.leaveChannel).toHaveBeenCalledWith('branch.7.menu')
  })

  it('lỗi mạng giữ menu cũ; chi nhánh tạm đóng thì báo', async () => {
    const fetch = vi.spyOn(menus, 'fetchBranchMenu').mockResolvedValue(menu(50000))
    const w = await mountView()
    const changed = echoMocks.listeners.get('.MenuChanged')!

    fetch.mockRejectedValue(new ApiError(0, 'Mất mạng', { code: 'network_error' }))
    changed()
    await flushPromises()
    expect(w.text()).toContain('50.000')

    fetch.mockRejectedValue(new ApiError(409, 'Tạm đóng', { code: 'branch_unavailable' }))
    changed()
    await flushPromises()
    expect(w.text()).toContain('Quán đang tạm nghỉ')
    w.unmount()
  })
})
