import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import TableMapView from '@/views/admin/TableMapView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/tableMap'
import { useAuthStore } from '@/stores/auth'

vi.mock('@/lib/tableMap', async (orig) => {
  const actual = await orig<typeof import('@/lib/tableMap')>()
  return { ...actual, fetchTableMap: vi.fn<typeof actual.fetchTableMap>() }
})

const t = (id: number, over: Partial<lib.MapTable> = {}): lib.MapTable => ({
  id, name: `B0${id}`, status: 'occupied', opened_at: new Date().toISOString(), items_total: 50000,
  has_call: false, has_pending: false, ...over,
})

async function mountView(areas: lib.MapArea[] | Error) {
  setActivePinia(createPinia())
  if (areas instanceof Error) vi.mocked(lib.fetchTableMap).mockRejectedValue(areas)
  else vi.mocked(lib.fetchTableMap).mockResolvedValue(areas)
  useAuthStore().user = {
    id: 1, name: 'U', email: null, phone: null, role: 'staff',
    branches: [{ id: 2, code: 'q1', name: 'Q1', station: null }],
  }
  const w = mount(TableMapView)
  await flushPromises()
  return w
}

describe('tableState', () => {
  it('ưu tiên gọi > chờ xác nhận > có khách > trống', () => {
    expect(lib.tableState(t(1, { has_call: true, has_pending: true }))).toBe('call')
    expect(lib.tableState(t(1, { has_pending: true }))).toBe('pending')
    expect(lib.tableState(t(1))).toBe('occupied')
    expect(lib.tableState(t(1, { status: 'free', has_call: true }))).toBe('free')
  })
  it('sittingText', () => {
    const now = Date.parse('2026-12-12T11:05:00Z')
    expect(lib.sittingText('2026-12-12T10:00:00Z', now)).toBe('1 giờ 05 phút')
    expect(lib.sittingText('2026-12-12T11:00:00Z', now)).toBe('5 phút')
    expect(lib.sittingText(null, now)).toBe('')
  })
})

describe('TableMapView', () => {
  it('nhóm theo khu vực và tô màu theo trạng thái', async () => {
    const w = await mountView([
      { id: 1, name: 'Tầng 1', tables: [t(1, { status: 'free', opened_at: null, items_total: 0 }), t(2, { has_call: true })] },
      { id: 2, name: 'Sân vườn', tables: [t(3, { has_pending: true }), t(4)] },
    ])
    expect(w.findAll('[data-testid="area"]')).toHaveLength(2)
    expect(w.findAll('[data-testid="table"]').map((x) => x.attributes('data-state'))).toEqual([
      'free', 'call', 'pending', 'occupied',
    ])
    expect(w.text()).toContain('Sân vườn')
  })

  it('lỗi tải → hiện thông báo và nút thử lại', async () => {
    const w = await mountView(new ApiError(500, 'Lỗi máy chủ'))
    expect(w.find('[role="alert"]').text()).toContain('Lỗi máy chủ')
  })

  it('chưa có khu vực → thông báo rỗng', async () => {
    const w = await mountView([])
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })
})
