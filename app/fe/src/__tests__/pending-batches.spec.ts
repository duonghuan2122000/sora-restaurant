import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import PendingBatchesView from '@/views/admin/PendingBatchesView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/serviceBatches'
import { useAuthStore } from '@/stores/auth'

vi.mock('@/lib/serviceBatches', () => ({
  fetchPendingBatches: vi.fn<typeof lib.fetchPendingBatches>(),
  confirmBatch: vi.fn<typeof lib.confirmBatch>(),
}))

const batch = (id: number, table: string): lib.PendingBatch => ({
  id, session_id: 1, table_name: table, source: 'customer', note: null,
  items: [{ id: id * 10, name: 'Phở bò', qty: 2, note: 'ít hành', options: null }],
})

async function mountView(list: lib.PendingBatch[]) {
  setActivePinia(createPinia())
  vi.mocked(lib.fetchPendingBatches).mockResolvedValue(list)
  useAuthStore().user = {
    id: 1, name: 'U', email: null, phone: null, role: 'staff',
    branches: [{ id: 2, code: 'q1', name: 'Q1', station: null }],
  }
  const w = mount(PendingBatchesView)
  await flushPromises()
  return w
}

describe('PendingBatchesView', () => {
  beforeEach(() => vi.clearAllMocks())

  it('hiện lượt gọi và món', async () => {
    const w = await mountView([batch(1, 'B01')])
    expect(lib.fetchPendingBatches).toHaveBeenCalledWith(2)
    expect(w.text()).toContain('B01')
    expect(w.text()).toContain('2 × Phở bò')
  })

  it('danh sách rỗng', async () => {
    const w = await mountView([])
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('xác nhận xong thì bỏ lượt khỏi danh sách', async () => {
    const w = await mountView([batch(1, 'B01'), batch(2, 'B02')])
    vi.mocked(lib.confirmBatch).mockResolvedValue({ id: 1, status: 'confirmed', confirmed_by: 1, items_cooking: 1 })
    await w.find('[data-testid="confirm"]').trigger('click')
    await flushPromises()
    expect(lib.confirmBatch).toHaveBeenCalledWith(2, 1)
    expect(w.findAll('[data-testid="batch"]')).toHaveLength(1)
  })

  it('409 đã xác nhận → báo lỗi và tải lại', async () => {
    const w = await mountView([batch(1, 'B01')])
    vi.mocked(lib.confirmBatch).mockRejectedValue(
      new ApiError(409, 'Lượt gọi đã được xác nhận.', { code: 'batch_not_pending' }),
    )
    vi.mocked(lib.fetchPendingBatches).mockResolvedValue([])
    await w.find('[data-testid="confirm"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="problem"]').text()).toContain('đã được xác nhận')
    expect(lib.fetchPendingBatches).toHaveBeenCalledTimes(2)
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })
})
