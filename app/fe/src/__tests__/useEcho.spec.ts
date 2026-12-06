import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick } from 'vue'
import { mount } from '@vue/test-utils'

const mocks = vi.hoisted(() => ({
  handler: null as null | ((s: { current: string }) => void),
  disconnect: vi.fn<() => void>(),
  createEcho: vi.fn<() => unknown>(),
}))
mocks.createEcho.mockImplementation(() => ({
  disconnect: mocks.disconnect,
  connector: {
    pusher: {
      connection: {
        state: 'connected',
        bind: (_: string, cb: (s: { current: string }) => void) => (mocks.handler = cb),
      },
    },
  },
}))
vi.mock('@/lib/echo', () => ({ createEcho: mocks.createEcho }))

import { mapState, useEcho } from '@/composables/useEcho'
import ConnectionBanner from '@/components/ConnectionBanner.vue'

const Host = defineComponent({
  setup() {
    useEcho()
    return () => h(ConnectionBanner)
  },
})

describe('useEcho', () => {
  beforeEach(() => {
    mocks.disconnect.mockClear()
    mocks.createEcho.mockClear()
  })

  it('ánh xạ trạng thái pusher', () => {
    expect(mapState('connected')).toBe('connected')
    expect(mapState('connecting')).toBe('connecting')
    for (const s of ['unavailable', 'failed', 'disconnected']) expect(mapState(s)).toBe('offline')
  })

  it('chia sẻ một instance, hiện/ẩn banner theo kết nối, đóng khi component cuối rời', async () => {
    const a = mount(Host)
    const b = mount(Host)
    expect(mocks.createEcho).toHaveBeenCalledTimes(1)
    expect(a.text()).toBe('')

    mocks.handler!({ current: 'unavailable' })
    await nextTick()
    expect(a.text()).toContain('Mất kết nối')

    mocks.handler!({ current: 'connected' })
    await nextTick()
    expect(a.text()).toBe('')

    a.unmount()
    expect(mocks.disconnect).not.toHaveBeenCalled()
    b.unmount()
    expect(mocks.disconnect).toHaveBeenCalledTimes(1)
  })
})
