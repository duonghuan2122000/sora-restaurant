import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import PriceHistoryDialog from '@/components/admin/PriceHistoryDialog.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/priceHistory'

vi.mock('@/lib/priceHistory', async (orig) => {
  const actual = await orig<typeof import('@/lib/priceHistory')>()
  return { ...actual, fetchPriceHistory: vi.fn<typeof actual.fetchPriceHistory>() }
})
const fetchMock = vi.mocked(lib.fetchPriceHistory)
const mountIt = () => mount(PriceHistoryDialog, { props: { itemId: 1, itemName: 'Phở bò' } })

const row = (id: number, at: string, extra: Partial<lib.PriceHistoryEntry> = {}): lib.PriceHistoryEntry => ({
  id, branch_id: null, branch_name: null, old_price: 50000, new_price: 55000,
  changed_by: 'Chủ quán', changed_at: at, ...extra,
})

describe('sortNewestFirst', () => {
  it('xếp mới nhất trước', () => {
    const r = lib.sortNewestFirst([row(1, '2026-01-01T00:00:00Z'), row(2, '2026-02-01T00:00:00Z')])
    expect(r.map((x) => x.id)).toEqual([2, 1])
  })
})

describe('PriceHistoryDialog', () => {
  beforeEach(() => fetchMock.mockReset())

  it('hiện thời điểm, người sửa, giá cũ → mới và phạm vi', async () => {
    fetchMock.mockResolvedValue([row(1, '2026-01-01T03:00:00Z', { branch_id: 2, branch_name: 'Q1' })])
    const w = mountIt()
    await flushPromises()
    const t = w.get('[data-testid="history-list"]').text()
    expect(t).toContain('Q1')
    expect(t).toContain('Chủ quán')
    expect(t).toContain('50.000')
    expect(t).toContain('→')
    expect(t).toContain('55.000')
  })

  it('giá chung hiện nhãn "Giá chung"', async () => {
    fetchMock.mockResolvedValue([row(1, '2026-01-01T03:00:00Z')])
    const w = mountIt()
    await flushPromises()
    expect(w.text()).toContain('Giá chung')
  })

  it('trạng thái rỗng', async () => {
    fetchMock.mockResolvedValue([])
    const w = mountIt()
    await flushPromises()
    expect(w.find('[data-testid="history-empty"]').exists()).toBe(true)
  })

  it('lỗi hiện thông báo', async () => {
    fetchMock.mockRejectedValueOnce(new ApiError(500, 'Lỗi máy chủ', { code: 'server_error' }))
    const w = mountIt()
    await flushPromises()
    expect(w.get('[data-testid="history-error"]').text()).toContain('Lỗi máy chủ')
  })
})
