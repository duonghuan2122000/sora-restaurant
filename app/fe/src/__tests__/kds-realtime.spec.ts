import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { nextTick } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import type Echo from 'laravel-echo'
import KdsBoardView from '@/views/kds/KdsBoardView.vue'
import * as lib from '@/lib/kdsCards'
import { subscribeKitchen } from '@/lib/kdsCards'
import { useAuthStore } from '@/stores/auth'

const mocks = vi.hoisted(() => ({
  listens: [] as { channel: string; event: string; cb: () => void }[],
  left: [] as string[],
  stateHandler: null as null | ((s: { current: string }) => void),
}))

vi.mock('@/lib/echo', () => ({
  createEcho: () => ({
    disconnect: () => {},
    private: (name: string) => ({
      listen: (event: string, cb: () => void) => {
        mocks.listens.push({ channel: name, event, cb })
        return undefined
      },
    }),
    leaveChannel: (name: string) => {
      mocks.left.push(name)
    },
    connector: {
      pusher: {
        connection: {
          state: 'connected',
          bind: (_: string, cb: (s: { current: string }) => void) => {
            mocks.stateHandler = cb
          },
        },
      },
    },
  }),
}))

vi.mock('@/lib/kdsCards', async (orig) => ({
  ...(await orig<typeof lib>()),
  fetchKitchenItems: vi.fn<typeof lib.fetchKitchenItems>(),
  fetchKitchenAlertMinutes: vi.fn<typeof lib.fetchKitchenAlertMinutes>(),
}))

const item = (id: number, batch: number, table: string): lib.KitchenItem => ({
  id,
  batch_id: batch,
  session_id: 1,
  table_name: table,
  name: 'Phở bò',
  qty: 1,
  note: null,
  options: null,
  batch_note: null,
  cooking_at: new Date().toISOString(),
})

describe('subscribeKitchen (RT-05)', () => {
  it('nghe kênh branch.{id}.kitchen với 2 sự kiện tên trần (dấu . đầu) và rời kênh khi hủy', () => {
    const events: string[] = []
    const privateFn = vi.fn<(name: string) => { listen: (event: string, cb: () => void) => () => void }>(
      (name) => ({
        listen: (event: string, cb: () => void) => {
          events.push(`${name}:${event}`)
          return cb
        },
      }),
    )
    const leaveChannel = vi.fn<(name: string) => void>()
    const onChange = vi.fn<() => void>()
    const fake = { private: privateFn, leaveChannel } as unknown as Echo<'reverb'>

    const off = subscribeKitchen(fake, 7, onChange)
    expect(privateFn).toHaveBeenCalledWith('branch.7.kitchen')
    expect(events).toEqual([
      'branch.7.kitchen:.OrderBatchConfirmed',
      'branch.7.kitchen:.OrderItemCancelled',
    ])

    off()
    expect(leaveChannel).toHaveBeenCalledWith('private-branch.7.kitchen')
  })
})

async function mountView() {
  setActivePinia(createPinia())
  vi.mocked(lib.fetchKitchenItems).mockResolvedValue([item(1, 10, 'B01')])
  vi.mocked(lib.fetchKitchenAlertMinutes).mockResolvedValue({ kitchen_alert_minutes: 15 })
  const auth = useAuthStore()
  auth.user = {
    id: 1,
    name: 'Quản lý',
    email: null,
    phone: null,
    role: 'manager',
    branches: [
      { id: 2, code: 'q1', name: 'Q1', station: null },
      { id: 3, code: 'q3', name: 'Q3', station: null },
    ],
  }
  auth.selectBranch(2)
  const w = mount(KdsBoardView)
  await flushPromises()
  return w
}

describe('KdsBoardView — realtime kênh bếp (RT-05)', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    mocks.listens = []
    mocks.left = []
  })

  it('đăng ký kênh bếp của chi nhánh đang chọn; nhận sự kiện thì tải lại danh sách', async () => {
    const w = await mountView()
    expect(lib.fetchKitchenItems).toHaveBeenCalledTimes(1)
    expect(mocks.listens.map((l) => `${l.channel}:${l.event}`)).toEqual([
      'branch.2.kitchen:.OrderBatchConfirmed',
      'branch.2.kitchen:.OrderItemCancelled',
    ])

    vi.mocked(lib.fetchKitchenItems).mockResolvedValue([item(1, 10, 'B01'), item(2, 11, 'B02')])
    mocks.listens[0]!.cb()
    await flushPromises()
    expect(lib.fetchKitchenItems).toHaveBeenCalledTimes(2)
    expect(w.findAll('[data-testid="kds-card"]')).toHaveLength(2)

    // Sự kiện hủy món cũng tải lại đúng danh sách trạm đang chọn.
    vi.mocked(lib.fetchKitchenItems).mockResolvedValue([item(1, 10, 'B01')])
    mocks.listens[1]!.cb()
    await flushPromises()
    expect(lib.fetchKitchenItems).toHaveBeenLastCalledWith(2, 'kitchen')
    expect(w.findAll('[data-testid="kds-card"]')).toHaveLength(1)
  })

  it('đổi chi nhánh thì rời kênh cũ và nghe kênh mới; rời trang thì rời kênh', async () => {
    const w = await mountView()
    expect(mocks.listens).toHaveLength(2)

    useAuthStore().selectBranch(3)
    await flushPromises()
    expect(mocks.left).toEqual(['private-branch.2.kitchen'])
    expect(mocks.listens.slice(2).map((l) => l.channel)).toEqual(['branch.3.kitchen', 'branch.3.kitchen'])
    expect(lib.fetchKitchenItems).toHaveBeenLastCalledWith(3, 'kitchen')

    w.unmount()
    expect(mocks.left).toEqual(['private-branch.2.kitchen', 'private-branch.3.kitchen'])
  })

  it('mất kết nối thì hiện banner "Mất kết nối"', async () => {
    const w = await mountView()
    expect(w.text()).not.toContain('Mất kết nối')
    mocks.stateHandler!({ current: 'unavailable' })
    await nextTick()
    expect(w.text()).toContain('Mất kết nối')
    mocks.stateHandler!({ current: 'connected' })
    await nextTick()
    expect(w.text()).not.toContain('Mất kết nối')
  })
})
