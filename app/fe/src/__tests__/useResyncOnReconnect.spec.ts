import { describe, expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick } from 'vue'
import { mount } from '@vue/test-utils'

const mocks = vi.hoisted(() => ({
  handler: null as null | ((s: { current: string }) => void),
}))
vi.mock('@/lib/echo', () => ({
  createEcho: () => ({
    disconnect: () => {},
    connector: {
      pusher: {
        connection: {
          state: 'connecting',
          bind: (_: string, cb: (s: { current: string }) => void) => (mocks.handler = cb),
        },
      },
    },
  }),
}))

import { useEcho } from '@/composables/useEcho'
import { useResyncOnReconnect } from '@/composables/useResyncOnReconnect'

async function emit(current: string) {
  mocks.handler?.({ current })
  await nextTick()
}

describe('useResyncOnReconnect', () => {
  it('chỉ tải lại khi nối lại sau mất kết nối, không tải ở lần đầu, dừng khi rời trang', async () => {
    const reload = vi.fn<() => void>()
    const wrapper = mount(
      defineComponent({
        setup() {
          useEcho()
          useResyncOnReconnect(reload)
          return () => h('div')
        },
      }),
    )
    await emit('connected')
    expect(reload).not.toHaveBeenCalled()

    await emit('unavailable')
    await emit('connecting')
    await emit('connected')
    expect(reload).toHaveBeenCalledTimes(1)

    await emit('connected')
    expect(reload).toHaveBeenCalledTimes(1)

    wrapper.unmount()
    await emit('failed')
    await emit('connected')
    expect(reload).toHaveBeenCalledTimes(1)
  })
})
