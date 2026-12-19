import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import KdsBoardView from '@/views/kds/KdsBoardView.vue'
import * as lib from '@/lib/kdsCards'
import { useAuthStore, type AuthRole } from '@/stores/auth'

vi.mock('@/lib/kdsCards', async (orig) => ({
  ...(await orig<typeof lib>()),
  fetchKitchenItems: vi.fn<typeof lib.fetchKitchenItems>(),
  fetchKitchenAlertMinutes: vi.fn<typeof lib.fetchKitchenAlertMinutes>(),
}))

vi.mock('@/lib/serviceBatches', async (orig) => ({
  ...(await orig<typeof import('@/lib/serviceBatches')>()),
  cancelItem: vi.fn<typeof import('@/lib/serviceBatches').cancelItem>(),
}))

const item = (id: number, batch: number, table: string, extra: Partial<lib.KitchenItem> = {}): lib.KitchenItem => ({
  id, batch_id: batch, session_id: 1, table_name: table, name: 'Phở bò', qty: 2, note: null,
  options: ['Tái'], batch_note: null, cooking_at: new Date().toISOString(), ...extra,
})

async function mountView(
  list: lib.KitchenItem[],
  role: AuthRole = 'kitchen',
  threshold: number | 'error' = 15,
) {
  setActivePinia(createPinia())
  vi.mocked(lib.fetchKitchenItems).mockResolvedValue(list)
  if (threshold === 'error')
    vi.mocked(lib.fetchKitchenAlertMinutes).mockRejectedValue(new Error('không đọc được ngưỡng'))
  else vi.mocked(lib.fetchKitchenAlertMinutes).mockResolvedValue({ kitchen_alert_minutes: threshold })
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
    vi.mocked(lib.fetchKitchenAlertMinutes).mockResolvedValue({ kitchen_alert_minutes: 15 })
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

describe('KdsBoardView — thẻ quá ngưỡng đổi màu (K-05)', () => {
  beforeEach(() => vi.clearAllMocks())

  const minutesAgo = (m: number) => new Date(Date.now() - m * 60000).toISOString()

  it('isOverdue: tới hoặc vượt ngưỡng là quá giờ', () => {
    const t = Date.parse('2026-01-01T00:30:00Z')
    expect(lib.isOverdue('2026-01-01T00:15:00Z', t, 15)).toBe(true)
    expect(lib.isOverdue('2026-01-01T00:15:01Z', t, 15)).toBe(false)
    expect(lib.isOverdue('2026-01-01T00:00:00Z', t, 20)).toBe(true)
    expect(lib.isOverdue('2026-01-01T00:11:00Z', t, 20)).toBe(false)
  })

  it('thẻ chờ 14 phút giữ màu thường, thẻ chờ 15 phút đổi màu cảnh báo', async () => {
    const w = await mountView([
      item(1, 7, 'B01', { cooking_at: minutesAgo(14.5) }),
      item(2, 8, 'B02', { cooking_at: minutesAgo(15.5) }),
    ])
    expect(lib.fetchKitchenAlertMinutes).toHaveBeenCalledWith(2)
    const cards = w.findAll('[data-testid="kds-card"]')
    expect(cards[0]!.classes()).not.toContain('sora-kds-card--alert')
    expect(cards[1]!.classes()).toContain('sora-kds-card--alert')
  })

  it('dùng ngưỡng chi nhánh đã cấu hình thay cho mặc định', async () => {
    const w = await mountView(
      [
        item(1, 7, 'B01', { cooking_at: minutesAgo(16.5) }),
        item(2, 8, 'B02', { cooking_at: minutesAgo(20.5) }),
      ],
      'kitchen',
      20,
    )
    const cards = w.findAll('[data-testid="kds-card"]')
    expect(cards[0]!.classes()).not.toContain('sora-kds-card--alert')
    expect(cards[1]!.classes()).toContain('sora-kds-card--alert')
  })

  it('không đọc được ngưỡng thì dùng mặc định 15 phút và vẫn hiện thẻ', async () => {
    const w = await mountView([item(1, 7, 'B01', { cooking_at: minutesAgo(16.5) })], 'kitchen', 'error')
    expect(w.findAll('[data-testid="kds-card"]')).toHaveLength(1)
    expect(w.find('[data-testid="kds-card"]').classes()).toContain('sora-kds-card--alert')
    expect(w.find('[role="alert"]').exists()).toBe(false)
  })
})
