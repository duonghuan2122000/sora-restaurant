import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { nextTick } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import PendingBatchesView from '@/views/admin/PendingBatchesView.vue'
import * as lib from '@/lib/serviceBatches'
import { useAuthStore, type AuthRole } from '@/stores/auth'

vi.mock('@/lib/serviceBatches', async (orig) => ({
  ...(await orig<typeof lib>()),
  fetchPendingBatches: vi.fn<typeof lib.fetchPendingBatches>(),
  confirmBatch: vi.fn<typeof lib.confirmBatch>(),
  updateBatch: vi.fn<typeof lib.updateBatch>(),
  cancelItem: vi.fn<typeof lib.cancelItem>(),
}))

// Echo giả: ghi lại listener theo kênh, cho test bắn sự kiện và điều khiển trạng thái kết nối.
const echoMock = vi.hoisted(() => {
  type Listener = () => void
  const channels = new Map<string, Map<string, Listener[]>>()
  const state: { handler: null | ((s: { current: string }) => void) } = { handler: null }
  const leaveChannel = vi.fn<(name: string) => void>((name) => {
    channels.delete(name)
  })
  const createEcho = vi.fn<() => unknown>(() => ({
    disconnect: () => {},
    leaveChannel,
    private: (name: string) => ({
      name,
      listen(event: string, cb: Listener) {
        const listeners = channels.get(name) ?? new Map<string, Listener[]>()
        listeners.set(event, [...(listeners.get(event) ?? []), cb])
        channels.set(name, listeners)
        return this
      },
    }),
    connector: {
      pusher: {
        connection: {
          state: 'connected',
          bind: (_: string, cb: (s: { current: string }) => void) => {
            state.handler = cb
          },
        },
      },
    },
  }))
  return { channels, state, leaveChannel, createEcho }
})

vi.mock('@/lib/echo', () => ({ createEcho: echoMock.createEcho }))

const branches = [
  { id: 2, code: 'q1', name: 'Q1', station: null },
  { id: 3, code: 'q3', name: 'Q3', station: null },
]

const batch = (id: number, table: string): lib.PendingBatch => ({
  id, session_id: 1, table_name: table, source: 'guest', note: null,
  items: [{ id: id * 10, name: 'Phở bò', qty: 2, note: null, options: null }],
})

function emit(channel: string, event = '.order.batch.created') {
  for (const cb of echoMock.channels.get(channel)?.get(event) ?? []) cb()
}

let wrappers: VueWrapper[] = []

async function mountView(list: lib.PendingBatch[], role: AuthRole = 'staff', branch: number | null = 2) {
  setActivePinia(createPinia())
  const auth = useAuthStore()
  auth.user = { id: 1, name: 'U', email: null, phone: null, role, branches }
  if (branch !== null) auth.selectBranch(branch)
  vi.mocked(lib.fetchPendingBatches).mockResolvedValue(list)
  const w = mount(PendingBatchesView)
  wrappers.push(w)
  await flushPromises()
  return { w, auth }
}

describe('PendingBatchesView — realtime lượt gọi mới (RT-04)', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    echoMock.channels.clear()
    echoMock.state.handler = null
    sessionStorage.clear()
  })
  afterEach(() => {
    for (const w of wrappers) w.unmount()
    wrappers = []
  })

  it('nghe kênh chi nhánh và tải lại danh sách khi có lượt gọi mới', async () => {
    const { w } = await mountView([batch(1, 'B01')])
    expect(echoMock.channels.has('branch.2.service')).toBe(true)
    expect(echoMock.channels.get('branch.2.service')?.has('.order.batch.created')).toBe(true)

    vi.mocked(lib.fetchPendingBatches).mockResolvedValue([batch(1, 'B01'), batch(2, 'B02')])
    emit('branch.2.service')
    await flushPromises()

    expect(lib.fetchPendingBatches).toHaveBeenCalledTimes(2)
    expect(w.text()).toContain('B02')
  })

  it('đổi chi nhánh thì rời kênh cũ, nghe kênh mới', async () => {
    const { auth } = await mountView([batch(1, 'B01')])
    auth.selectBranch(3)
    await flushPromises()

    expect(echoMock.leaveChannel).toHaveBeenCalledWith('branch.2.service')
    expect(lib.fetchPendingBatches).toHaveBeenLastCalledWith(3)
    expect(echoMock.channels.has('branch.3.service')).toBe(true)

    vi.mocked(lib.fetchPendingBatches).mockResolvedValue([batch(3, 'C03')])
    emit('branch.2.service')
    await flushPromises()
    expect(lib.fetchPendingBatches).toHaveBeenCalledTimes(2)

    emit('branch.3.service')
    await flushPromises()
    expect(lib.fetchPendingBatches).toHaveBeenCalledTimes(3)
  })

  it('rời trang thì rời kênh và không tải thêm', async () => {
    const { w } = await mountView([batch(1, 'B01')])
    w.unmount()
    wrappers = []
    expect(echoMock.leaveChannel).toHaveBeenCalledWith('branch.2.service')

    emit('branch.2.service')
    await flushPromises()
    expect(lib.fetchPendingBatches).toHaveBeenCalledTimes(1)
  })

  it('chưa chọn chi nhánh thì không nghe kênh nào', async () => {
    await mountView([], 'owner', null)
    expect(echoMock.channels.size).toBe(0)
    expect(lib.fetchPendingBatches).not.toHaveBeenCalled()
  })

  it('mất kết nối hiện banner, nối lại thì tải lại danh sách (BR-12)', async () => {
    const { w } = await mountView([batch(1, 'B01')])
    echoMock.state.handler!({ current: 'unavailable' })
    await nextTick()
    expect(w.text()).toContain('Mất kết nối')

    vi.mocked(lib.fetchPendingBatches).mockResolvedValue([batch(1, 'B01'), batch(2, 'B02')])
    echoMock.state.handler!({ current: 'connected' })
    await flushPromises()

    expect(w.text()).not.toContain('Mất kết nối')
    expect(lib.fetchPendingBatches).toHaveBeenCalledTimes(2)
    expect(w.text()).toContain('B02')
  })
})
