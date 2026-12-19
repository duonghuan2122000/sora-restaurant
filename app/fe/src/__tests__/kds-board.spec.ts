import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import KdsBoardView from '@/views/kds/KdsBoardView.vue'
import * as lib from '@/lib/kdsCards'
import { useAuthStore, type AuthRole } from '@/stores/auth'

vi.mock('@/lib/kdsCards', async (orig) => ({
  ...(await orig<typeof lib>()),
  fetchKitchenItems: vi.fn<typeof lib.fetchKitchenItems>(),
}))

vi.mock('@/lib/serviceBatches', async (orig) => ({
  ...(await orig<typeof import('@/lib/serviceBatches')>()),
  cancelItem: vi.fn<typeof import('@/lib/serviceBatches').cancelItem>(),
}))

const item = (id: number, batch: number, table: string, extra: Partial<lib.KitchenItem> = {}): lib.KitchenItem => ({
  id, batch_id: batch, session_id: 1, table_name: table, name: 'Phở bò', qty: 2, note: null,
  options: ['Tái'], batch_note: null, cooking_at: new Date().toISOString(), ...extra,
})

async function mountView(list: lib.KitchenItem[], role: AuthRole = 'kitchen') {
  setActivePinia(createPinia())
  vi.mocked(lib.fetchKitchenItems).mockResolvedValue(list)
  useAuthStore().user = {
    id: 1, name: 'U', email: null, phone: null, role,
    branches: [{ id: 2, code: 'q1', name: 'Q1', station: 'kitchen' }],
  }
  const w = mount(KdsBoardView)
  await flushPromises()
  return w
}

describe('lib/kdsCards', () => {
  it('gom món theo batch_id, giữ thứ tự cũ nhất trước', () => {
    const cards = lib.groupByBatch([item(1, 7, 'B1'), item(2, 8, 'B2'), item(3, 7, 'B1')])
    expect(cards.map((c) => [c.batch_id, c.items.length])).toEqual([[7, 2], [8, 1]])
  })

  it('waitMinutes làm tròn xuống, không âm', () => {
    const t = Date.parse('2026-01-01T00:10:00Z')
    expect(lib.waitMinutes('2026-01-01T00:00:00Z', t + 59000)).toBe(10)
    expect(lib.waitMinutes('2026-01-01T00:20:00Z', t)).toBe(0)
  })

  it('optionLabels nhận chuỗi hoặc đối tượng có name', () => {
    expect(lib.optionLabels(['A', { name: 'B' }, null])).toEqual(['A', 'B'])
    expect(lib.optionLabels(null)).toEqual([])
  })
})

describe('mergeItems', () => {
  it('gộp cùng tên + tùy chọn + ghi chú, tách khi khác', () => {
    const m = lib.mergeItems([
      item(1, 7, 'B1', { qty: 3 }),
      item(2, 8, 'B2', { qty: 4 }),
      item(3, 8, 'B2', { qty: 1, note: 'không hành' }),
      item(4, 8, 'B2', { qty: 1, options: ['Chín'] }),
    ])
    expect(m.map((x) => [x.qty, x.tables])).toEqual([[7, ['B1', 'B2']], [1, ['B2']], [1, ['B2']]])
  })
})

describe('KdsBoardView', () => {
  beforeEach(() => vi.clearAllMocks())

  it('hiện một thẻ cho mỗi lượt gọi, kèm bàn, giờ chờ và ghi chú tô nổi', async () => {
    const w = await mountView([
      item(1, 7, 'B01', { note: 'không hành', batch_note: 'gấp' }),
      item(2, 7, 'B01'),
      item(3, 8, 'B02'),
    ])
    expect(lib.fetchKitchenItems).toHaveBeenCalledWith(2, undefined)
    expect(w.findAll('[data-testid="kds-card"]')).toHaveLength(2)
    expect(w.findAll('[data-testid="kds-item"]')).toHaveLength(3)
    expect(w.text()).toContain('B01')
    expect(w.find('[data-testid="card-wait"]').text()).toBe('0 phút')
    expect(w.find('[data-testid="batch-note"]').text()).toBe('gấp')
    expect(w.find('[data-testid="item-note"]').text()).toBe('không hành')
  })

  it('danh sách rỗng', async () => {
    const w = await mountView([])
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('manager phải truyền trạm và đổi trạm thì tải lại', async () => {
    const w = await mountView([], 'manager')
    expect(lib.fetchKitchenItems).toHaveBeenCalledWith(2, 'kitchen')
    await w.find('[data-testid="station-select"]').setValue('bar')
    await flushPromises()
    expect(lib.fetchKitchenItems).toHaveBeenLastCalledWith(2, 'bar')
  })

  it('lỗi hiện thông báo và nút thử lại', async () => {
    setActivePinia(createPinia())
    vi.mocked(lib.fetchKitchenItems).mockRejectedValue(new Error('x'))
    useAuthStore().user = {
      id: 1, name: 'U', email: null, phone: null, role: 'kitchen',
      branches: [{ id: 2, code: 'q1', name: 'Q1', station: 'kitchen' }],
    }
    const w = mount(KdsBoardView)
    await flushPromises()
    expect(w.find('[role="alert"]').exists()).toBe(true)
  })

  it('bật Gộp món hiện "Phở bò × 7"', async () => {
    const w = await mountView([item(1, 7, 'B1', { qty: 3 }), item(2, 8, 'B2', { qty: 4 })])
    await w.find('[data-testid="merge-toggle"]').setValue(true)
    expect(w.find('[data-testid="merged-item"]').text()).toContain('Phở bò × 7')
  })
})
