import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import ChainRevenueView from '@/views/admin/ChainRevenueView.vue'
import * as lib from '@/lib/revenue'

vi.mock('@/lib/revenue', async (orig) => {
  const actual = await orig<typeof import('@/lib/revenue')>()
  return { ...actual, fetchChainRevenue: vi.fn<typeof actual.fetchChainRevenue>() }
})
const t = (revenue: number, sessions: number) => ({ sessions, items: sessions, revenue, avg_per_session: 0 })

describe('ChainRevenueView', () => {
  it('hiện từng chi nhánh và tổng chuỗi', async () => {
    vi.mocked(lib.fetchChainRevenue).mockResolvedValue({
      from: '2026-12-01',
      to: '2026-12-07',
      branches: [
        { branch_id: 1, code: 'a', name: 'Q1', ...t(400, 1) },
        { branch_id: 2, code: 'b', name: 'Q3', ...t(700, 1) },
      ],
      totals: t(1100, 2),
    })
    const w = mount(ChainRevenueView)
    await flushPromises()
    expect(w.findAll('[data-testid="branch-row"]')).toHaveLength(2)
    expect(w.get('[data-testid="chain-total"]').text()).toContain('1.100')
  })

  it('đánh dấu chi nhánh cao nhất/thấp nhất và hiện dòng trung bình', async () => {
    vi.mocked(lib.fetchChainRevenue).mockResolvedValue({
      from: '2026-12-01',
      to: '2026-12-07',
      branches: [
        { branch_id: 1, code: 'a', name: 'Q1', ...t(400, 1) },
        { branch_id: 2, code: 'b', name: 'Q3', ...t(700, 2) },
      ],
      totals: t(1100, 3),
    })
    const w = mount(ChainRevenueView)
    await flushPromises()
    expect(w.findAll('[data-testid="mark-high"]').length).toBeGreaterThan(0)
    expect(w.findAll('[data-testid="mark-low"]').length).toBeGreaterThan(0)
    expect(w.get('[data-testid="chain-avg-row"]').text()).toContain('550')
  })

  it('không đánh dấu khi chỉ có 1 chi nhánh', async () => {
    vi.mocked(lib.fetchChainRevenue).mockResolvedValue({
      from: '2026-12-01',
      to: '2026-12-07',
      branches: [{ branch_id: 1, code: 'a', name: 'Q1', ...t(400, 1) }],
      totals: t(400, 1),
    })
    const w = mount(ChainRevenueView)
    await flushPromises()
    expect(w.findAll('[data-testid="mark-high"]')).toHaveLength(0)
    expect(w.findAll('[data-testid="mark-low"]')).toHaveLength(0)
  })

  it('sắp xếp theo cột khi bấm tiêu đề', async () => {
    vi.mocked(lib.fetchChainRevenue).mockResolvedValue({
      from: '2026-12-01',
      to: '2026-12-07',
      branches: [
        { branch_id: 1, code: 'a', name: 'Q1', ...t(700, 1) },
        { branch_id: 2, code: 'b', name: 'Q3', ...t(400, 1) },
      ],
      totals: t(1100, 2),
    })
    const w = mount(ChainRevenueView)
    await flushPromises()
    const headers = w.findAll('th button')
    const revenueHeader = headers.find((h) => h.text().includes('Doanh thu'))!
    await revenueHeader.trigger('click')
    let rows = w.findAll('[data-testid="branch-row"]')
    expect(rows[0]!.text()).toContain('Q3')
    await revenueHeader.trigger('click')
    rows = w.findAll('[data-testid="branch-row"]')
    expect(rows[0]!.text()).toContain('Q1')
  })
})
