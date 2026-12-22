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
})
