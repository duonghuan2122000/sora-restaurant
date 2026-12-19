import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import CancelItemDialog from '@/components/admin/CancelItemDialog.vue'
import PendingBatchesView from '@/views/admin/PendingBatchesView.vue'
import KdsBoardView from '@/views/kds/KdsBoardView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/serviceBatches'
import * as kdsLib from '@/lib/kdsCards'
import { useAuthStore, type AuthRole } from '@/stores/auth'

// RT-05: KdsBoardView dùng useEcho — giả lập Echo để test không mở kết nối WebSocket thật.
vi.mock('@/lib/echo', () => ({
  createEcho: () => ({
    disconnect: () => {},
    private: () => ({ listen: () => {} }),
    leaveChannel: () => {},
    connector: { pusher: { connection: { state: 'connected', bind: () => {} } } },
  }),
}))

vi.mock('@/lib/serviceBatches', async (orig) => ({
  ...(await orig<typeof lib>()),
  fetchPendingBatches: vi.fn<typeof lib.fetchPendingBatches>(),
  confirmBatch: vi.fn<typeof lib.confirmBatch>(),
  updateBatch: vi.fn<typeof lib.updateBatch>(),
  cancelItem: vi.fn<typeof lib.cancelItem>(),
}))

vi.mock('@/lib/kdsCards', async (orig) => ({
  ...(await orig<typeof kdsLib>()),
  fetchKitchenItems: vi.fn<typeof kdsLib.fetchKitchenItems>(),
}))

// Màn chờ xác nhận nghe kênh realtime (RT-04): thay Echo bằng bản rỗng, không mở WebSocket trong test.
vi.mock('@/lib/echo', () => ({
  createEcho: () => ({
    disconnect: () => {},
    leaveChannel: () => {},
    private: (name: string) => ({ name, listen: () => undefined }),
    connector: { pusher: { connection: { state: 'connected', bind: () => {} } } },
  }),
}))

const branch = { id: 2, code: 'q1', name: 'Q1', station: null }
function setUser(role: AuthRole) {
  setActivePinia(createPinia())
  useAuthStore().user = { id: 1, name: 'U', email: null, phone: null, role, branches: [branch] }
}

const batch = (id: number, items: lib.PendingItem[]): lib.PendingBatch => ({
  id, session_id: 1, table_name: 'B01', source: 'guest', note: null, items,
})
const pendingItem = (id: number, name = 'Phở bò'): lib.PendingItem => ({
  id, name, qty: 2, note: null, options: null,
})

async function mountPending(list: lib.PendingBatch[]) {
  setUser('staff')
  vi.mocked(lib.fetchPendingBatches).mockResolvedValue(list)
  const w = mount(PendingBatchesView)
  await flushPromises()
  return w
}

const kdsItem = (id: number, batchId: number, extra: Partial<kdsLib.KitchenItem> = {}): kdsLib.KitchenItem => ({
  id, batch_id: batchId, session_id: 1, table_name: 'B01', name: 'Phở bò', qty: 2, note: null,
  options: null, batch_note: null, cooking_at: new Date().toISOString(), ...extra,
})

async function mountKds(list: kdsLib.KitchenItem[], role: AuthRole) {
  setUser(role)
  vi.mocked(kdsLib.fetchKitchenItems).mockResolvedValue(list)
  const w = mount(KdsBoardView)
  await flushPromises()
  return w
}

describe('validateCancelReason', () => {
  it('lý do tùy chọn được để trống; bắt buộc thì không', () => {
    expect(lib.validateCancelReason('   ', false)).toBeNull()
    expect(lib.validateCancelReason('   ', true)).toContain('phải nhập lý do')
    expect(lib.validateCancelReason('a'.repeat(501), false)).toContain('500')
    expect(lib.validateCancelReason('  hết nguyên liệu  ', true)).toBeNull()
  })
})

describe('CancelItemDialog', () => {
  it('món chờ xác nhận: để trống lý do vẫn xác nhận được', async () => {
    const w = mount(CancelItemDialog, { props: { label: '2 × Phở bò', required: false } })
    expect(w.findAll('[data-testid="cancel-reason-chip"]').map((c) => c.text())).toEqual([
      'Khách đổi ý', 'Làm sai', 'Hết nguyên liệu',
    ])
    await w.find('[data-testid="cancel-confirm"]').trigger('click')
    expect(w.emitted('confirm')).toEqual([[null]])
  })

  it('chọn gợi ý hoặc nhập lý do tự do (bỏ khoảng trắng)', async () => {
    const w = mount(CancelItemDialog, { props: { label: '2 × Phở bò', required: true } })
    await w.findAll('[data-testid="cancel-reason-chip"]')[2]!.trigger('click')
    await w.find('[data-testid="cancel-confirm"]').trigger('click')
    expect(w.emitted('confirm')).toEqual([['Hết nguyên liệu']])

    const w2 = mount(CancelItemDialog, { props: { label: '2 × Phở bò', required: true } })
    await w2.find('[data-testid="cancel-reason-input"]').setValue('  khách về trước  ')
    await w2.find('[data-testid="cancel-confirm"]').trigger('click')
    expect(w2.emitted('confirm')).toEqual([['khách về trước']])
  })

  it('món đang làm: chặn khi thiếu lý do hoặc quá 500 ký tự', async () => {
    const w = mount(CancelItemDialog, { props: { label: '2 × Phở bò', required: true } })
    await w.find('[data-testid="cancel-reason-input"]').setValue('   ')
    await w.find('[data-testid="cancel-confirm"]').trigger('click')
    expect(w.emitted('confirm')).toBeUndefined()
    expect(w.find('[data-testid="cancel-error"]').text()).toContain('phải nhập lý do')

    await w.find('[data-testid="cancel-reason-input"]').setValue('a'.repeat(501))
    await w.find('[data-testid="cancel-confirm"]').trigger('click')
    expect(w.emitted('confirm')).toBeUndefined()
    expect(w.find('[data-testid="cancel-error"]').text()).toContain('500')
  })

  it('hiện lỗi server và đóng bằng nút Thôi', async () => {
    const w = mount(CancelItemDialog, {
      props: { label: '2 × Phở bò', required: false, error: 'Không đủ quyền.' },
    })
    expect(w.find('[data-testid="cancel-error"]').text()).toBe('Không đủ quyền.')
    await w.find('[data-testid="cancel-dismiss"]').trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
    expect(w.emitted('confirm')).toBeUndefined()
  })
})

describe('PendingBatchesView hủy món', () => {
  beforeEach(() => vi.clearAllMocks())

  it('hủy món không lý do: bỏ món khỏi lượt; lượt rỗng biến mất', async () => {
    const w = await mountPending([batch(1, [pendingItem(10)])])
    expect(w.findAll('[data-testid="cancel-item"]')).toHaveLength(1)
    vi.mocked(lib.cancelItem).mockResolvedValue({ id: 10, status: 'cancelled', cancel_reason: null, cancelled_by: 1 })
    await w.find('[data-testid="cancel-item"]').trigger('click')
    await w.find('[data-testid="cancel-confirm"]').trigger('click')
    await flushPromises()
    expect(lib.cancelItem).toHaveBeenCalledWith(2, 10, null)
    expect(w.find('[data-testid="batch"]').exists()).toBe(false)
    expect(w.find('[data-testid="cancel-confirm"]').exists()).toBe(false)
  })

  it('chọn gợi ý lý do: gửi lý do, giữ lại món khác trong lượt', async () => {
    const w = await mountPending([batch(1, [pendingItem(10, 'Phở bò'), pendingItem(11, 'Trà đá')])])
    vi.mocked(lib.cancelItem).mockResolvedValue({ id: 10, status: 'cancelled', cancel_reason: 'Làm sai', cancelled_by: 1 })
    await w.findAll('[data-testid="cancel-item"]')[0]!.trigger('click')
    await w.findAll('[data-testid="cancel-reason-chip"]')[1]!.trigger('click')
    await w.find('[data-testid="cancel-confirm"]').trigger('click')
    await flushPromises()
    expect(lib.cancelItem).toHaveBeenCalledWith(2, 10, 'Làm sai')
    expect(w.text()).not.toContain('Phở bò')
    expect(w.text()).toContain('Trà đá')
  })

  it('409 xung đột: báo lỗi và tải lại danh sách', async () => {
    const w = await mountPending([batch(1, [pendingItem(10)])])
    vi.mocked(lib.cancelItem).mockRejectedValue(
      new ApiError(409, 'Lượt gọi đã được xác nhận.', { code: 'item_not_cancellable' }),
    )
    vi.mocked(lib.fetchPendingBatches).mockResolvedValue([])
    await w.find('[data-testid="cancel-item"]').trigger('click')
    await w.find('[data-testid="cancel-confirm"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="problem"]').text()).toContain('đã được xác nhận')
    expect(lib.fetchPendingBatches).toHaveBeenCalledTimes(2)
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('lỗi quyền/dữ liệu: giữ hộp thoại và hiện lỗi server', async () => {
    const w = await mountPending([batch(1, [pendingItem(10)])])
    vi.mocked(lib.cancelItem).mockRejectedValue(
      new ApiError(403, 'Chỉ Manager/Owner được hủy món đang làm.', { code: 'forbidden' }),
    )
    await w.find('[data-testid="cancel-item"]').trigger('click')
    await w.find('[data-testid="cancel-confirm"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="cancel-error"]').text()).toContain('Chỉ Manager/Owner')
    expect(w.find('[data-testid="batch"]').exists()).toBe(true)
  })

  it('đóng hộp thoại thì không gọi API', async () => {
    const w = await mountPending([batch(1, [pendingItem(10)])])
    await w.find('[data-testid="cancel-item"]').trigger('click')
    await w.find('[data-testid="cancel-dismiss"]').trigger('click')
    expect(lib.cancelItem).not.toHaveBeenCalled()
    expect(w.find('[data-testid="cancel-dismiss"]').exists()).toBe(false)
  })
})

describe('KdsBoardView hủy món đang làm', () => {
  beforeEach(() => vi.clearAllMocks())

  it('chỉ Manager/Owner thấy nút Hủy món; Kitchen và Staff thì không', async () => {
    for (const role of ['owner', 'manager'] as AuthRole[]) {
      const w = await mountKds([kdsItem(1, 7)], role)
      expect(w.findAll('[data-testid="kds-cancel"]')).toHaveLength(1)
    }
    for (const role of ['kitchen', 'staff'] as AuthRole[]) {
      const w = await mountKds([kdsItem(1, 7)], role)
      expect(w.findAll('[data-testid="kds-cancel"]')).toHaveLength(0)
    }
  })

  it('bắt buộc lý do: thiếu lý do thì không gọi API', async () => {
    const w = await mountKds([kdsItem(1, 7)], 'manager')
    await w.find('[data-testid="kds-cancel"]').trigger('click')
    await w.find('[data-testid="cancel-confirm"]').trigger('click')
    expect(lib.cancelItem).not.toHaveBeenCalled()
    expect(w.find('[data-testid="cancel-error"]').text()).toContain('phải nhập lý do')
  })

  it('chọn lý do rồi xác nhận: bỏ món khỏi thẻ, thẻ rỗng biến mất', async () => {
    const w = await mountKds([kdsItem(1, 7, { name: 'Phở bò' }), kdsItem(2, 8, { name: 'Trà đá' })], 'manager')
    vi.mocked(lib.cancelItem).mockResolvedValue({ id: 1, status: 'cancelled', cancel_reason: 'Hết nguyên liệu', cancelled_by: 1 })
    await w.findAll('[data-testid="kds-cancel"]')[0]!.trigger('click')
    await w.findAll('[data-testid="cancel-reason-chip"]')[2]!.trigger('click')
    await w.find('[data-testid="cancel-confirm"]').trigger('click')
    await flushPromises()
    expect(lib.cancelItem).toHaveBeenCalledWith(2, 1, 'Hết nguyên liệu')
    expect(w.text()).not.toContain('Phở bò')
    expect(w.text()).toContain('Trà đá')
  })

  it('409: báo lỗi và tải lại màn bếp', async () => {
    const w = await mountKds([kdsItem(1, 7)], 'owner')
    vi.mocked(lib.cancelItem).mockRejectedValue(
      new ApiError(409, 'Món không ở trạng thái có thể hủy.', { code: 'item_not_cancellable' }),
    )
    vi.mocked(kdsLib.fetchKitchenItems).mockResolvedValue([])
    await w.find('[data-testid="kds-cancel"]').trigger('click')
    await w.find('[data-testid="cancel-reason-input"]').setValue('hết nguyên liệu')
    await w.find('[data-testid="cancel-confirm"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="problem"]').text()).toContain('không ở trạng thái')
    expect(kdsLib.fetchKitchenItems).toHaveBeenCalledTimes(2)
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('chế độ gộp món không có nút hủy', async () => {
    const w = await mountKds([kdsItem(1, 7)], 'manager')
    await w.find('[data-testid="merge-toggle"]').setValue(true)
    expect(w.findAll('[data-testid="kds-cancel"]')).toHaveLength(0)
  })
})
