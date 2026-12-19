import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import PendingBatchesView from '@/views/admin/PendingBatchesView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/serviceBatches'
import { useAuthStore } from '@/stores/auth'

vi.mock('@/lib/serviceBatches', async (orig) => ({
  ...(await orig<typeof lib>()),
  fetchPendingBatches: vi.fn<typeof lib.fetchPendingBatches>(),
  confirmBatch: vi.fn<typeof lib.confirmBatch>(),
  updateBatch: vi.fn<typeof lib.updateBatch>(),
  cancelItem: vi.fn<typeof lib.cancelItem>(),
}))

// Màn nghe kênh realtime (RT-04): thay Echo bằng bản rỗng, không mở WebSocket trong test.
vi.mock('@/lib/echo', () => ({
  createEcho: () => ({
    disconnect: () => {},
    leaveChannel: () => {},
    private: (name: string) => ({ name, listen: () => undefined }),
    connector: { pusher: { connection: { state: 'connected', bind: () => {} } } },
  }),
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

  it('sửa: bớt số lượng + ghi chú, chỉ gửi phần đổi', async () => {
    const w = await mountView([batch(1, 'B01')])
    vi.mocked(lib.updateBatch).mockResolvedValue({
      id: 1, note: 'gấp', items: [{ id: 10, qty: 1, note: 'ít hành', line_total: 50000 }],
    })
    await w.find('[data-testid="edit"]').trigger('click')
    await w.find('[data-testid="edit-qty"]').setValue(1)
    await w.find('[data-testid="edit-batch-note"]').setValue('gấp')
    await w.find('[data-testid="save"]').trigger('click')
    await flushPromises()
    expect(lib.updateBatch).toHaveBeenCalledWith(2, 1, { note: 'gấp', items: [{ id: 10, qty: 1 }] })
    expect(w.text()).toContain('1 × Phở bò')
    expect(w.text()).toContain('gấp')
    expect(w.find('[data-testid="save"]').exists()).toBe(false)
  })

  it('sửa: không cho bỏ hết món và không gọi API', async () => {
    const w = await mountView([batch(1, 'B01')])
    await w.find('[data-testid="edit"]').trigger('click')
    await w.find('[data-testid="edit-qty"]').setValue(0)
    await w.find('[data-testid="save"]').trigger('click')
    await flushPromises()
    expect(lib.updateBatch).not.toHaveBeenCalled()
    expect(w.find('[data-testid="edit-error"]').text()).toContain('bỏ hết món')
  })

  it('sửa: 409 → báo lỗi và tải lại', async () => {
    const w = await mountView([batch(1, 'B01')])
    vi.mocked(lib.updateBatch).mockRejectedValue(
      new ApiError(409, 'Lượt gọi đã được xác nhận.', { code: 'batch_not_pending' }),
    )
    vi.mocked(lib.fetchPendingBatches).mockResolvedValue([])
    await w.find('[data-testid="edit"]').trigger('click')
    await w.find('[data-testid="edit-qty"]').setValue(1)
    await w.find('[data-testid="save"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="problem"]').text()).toContain('đã được xác nhận')
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('sửa: 422 hiện lỗi server', async () => {
    const w = await mountView([batch(1, 'B01')])
    vi.mocked(lib.updateBatch).mockRejectedValue(
      new ApiError(422, 'Dữ liệu không hợp lệ.', { errors: { 'items.0': ['Số lượng chỉ được giảm.'] } }),
    )
    await w.find('[data-testid="edit"]').trigger('click')
    await w.find('[data-testid="edit-qty"]').setValue(1)
    await w.find('[data-testid="save"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="edit-error"]').text()).toContain('chỉ được giảm')
  })
})
