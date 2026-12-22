import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import ReadyItemsView from '@/views/admin/ReadyItemsView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/readyItems'
import { useAuthStore } from '@/stores/auth'
import { emit } from './fixtures/echo'

vi.mock('@/lib/echo', () => import('./fixtures/echo'))

vi.mock('@/lib/readyItems', () => ({
  fetchReadyItems: vi.fn<typeof lib.fetchReadyItems>(),
  serveItem: vi.fn<typeof lib.serveItem>(),
}))

const item = (id: number, table: string): lib.ReadyItem => ({
  id, session_id: 1, table_name: table, name: 'Phở bò', qty: 2, note: 'ít hành', ready_at: '2026-01-01T00:00:00Z',
})

async function mountView(list: lib.ReadyItem[]) {
  setActivePinia(createPinia())
  vi.mocked(lib.fetchReadyItems).mockResolvedValue(list)
  useAuthStore().user = {
    id: 1, name: 'U', email: null, phone: null, role: 'staff',
    branches: [{ id: 2, code: 'q1', name: 'Q1', station: null }],
  }
  const w = mount(ReadyItemsView)
  await flushPromises()
  return w
}

describe('ReadyItemsView', () => {
  beforeEach(() => vi.clearAllMocks())

  it('hiện món chờ bưng', async () => {
    const w = await mountView([item(1, 'B01')])
    expect(lib.fetchReadyItems).toHaveBeenCalledWith(2)
    expect(w.text()).toContain('B01')
    expect(w.text()).toContain('2 × Phở bò')
  })

  it('danh sách rỗng', async () => {
    const w = await mountView([])
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('bưng xong thì bỏ món khỏi danh sách', async () => {
    const w = await mountView([item(1, 'B01'), item(2, 'B02')])
    vi.mocked(lib.serveItem).mockResolvedValue({ id: 1, status: 'served', served_at: 'x' })
    await w.find('[data-testid="serve"]').trigger('click')
    await flushPromises()
    expect(lib.serveItem).toHaveBeenCalledWith(2, 1)
    expect(w.findAll('[data-testid="ready-item"]')).toHaveLength(1)
  })

  it('409 → báo lỗi và tải lại', async () => {
    const w = await mountView([item(1, 'B01')])
    vi.mocked(lib.serveItem).mockRejectedValue(new ApiError(409, 'Món đã được bưng.', { code: 'item_not_ready' }))
    vi.mocked(lib.fetchReadyItems).mockResolvedValue([])
    await w.find('[data-testid="serve"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="problem"]').text()).toContain('đã được bưng')
    expect(lib.fetchReadyItems).toHaveBeenCalledTimes(2)
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('RT-11: sự kiện món sẵn sàng → tải lại danh sách', async () => {
    const w = await mountView([])
    vi.mocked(lib.fetchReadyItems).mockResolvedValue([item(1, 'B01')])
    emit('branch.2.service', '.order.ready.changed')
    await flushPromises()
    expect(w.findAll('[data-testid="ready-item"]')).toHaveLength(1)
  })
})
