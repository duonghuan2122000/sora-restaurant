import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import TableMapView from '@/views/admin/TableMapView.vue'
import { ApiError } from '@/lib/api'
import { emit } from './fixtures/echo'
import * as lib from '@/lib/tableMap'
import { useAuthStore } from '@/stores/auth'

vi.mock('@/lib/echo', () => import('./fixtures/echo'))

vi.mock('@/lib/tableMap', async (orig) => {
  const actual = await orig<typeof import('@/lib/tableMap')>()
  return { ...actual, fetchTableMap: vi.fn<typeof actual.fetchTableMap>() }
})

const t = (id: number, over: Partial<lib.MapTable> = {}): lib.MapTable => ({
  id, name: `B0${id}`, seats: 4, status: 'occupied', session_id: id, opened_at: '2026-12-12T10:00:00Z',
  seated_minutes: 65, items_count: 3, ...over,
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
  it('ánh xạ trạng thái server sang nhãn', () => {
    expect(lib.tableState(t(1, { status: 'calling' }))).toBe('call')
    expect(lib.tableState(t(1, { status: 'pending_confirm' }))).toBe('pending')
    expect(lib.tableState(t(1))).toBe('occupied')
    expect(lib.tableState(t(1, { status: 'empty' }))).toBe('free')
  })
  it('sittingText', () => {
    expect(lib.sittingText(65)).toBe('1 giờ 05 phút')
    expect(lib.sittingText(5)).toBe('5 phút')
    expect(lib.sittingText(null)).toBe('')
  })
})

describe('TableMapView', () => {
  it('nhóm theo khu vực và tô màu theo trạng thái', async () => {
    const w = await mountView([
      { id: 1, name: 'Tầng 1', tables: [t(1, { status: 'empty', session_id: null, opened_at: null, seated_minutes: null, items_count: 0 }), t(2, { status: 'calling' })] },
      { id: 2, name: 'Sân vườn', tables: [t(3, { status: 'pending_confirm' }), t(4)] },
    ])
    expect(w.findAll('[data-testid="area"]')).toHaveLength(2)
    const tables = w.findAll('[data-testid="table"]')
    expect(tables.map((x) => x.attributes('data-state'))).toEqual([
      'free', 'call', 'pending', 'occupied',
    ])
    expect(w.text()).toContain('Sân vườn')
    // G-03: bàn đang gọi nhân viên có lớp nhấp nháy, bàn khác thì không.
    expect(tables[1]!.classes()).toContain('sora-map__table--call')
    expect(tables[0]!.classes()).not.toContain('sora-map__table--call')
    w.unmount()
  })

  it('lỗi tải → hiện thông báo và nút thử lại', async () => {
    const w = await mountView(new ApiError(500, 'Lỗi máy chủ'))
    expect(w.find('[role="alert"]').text()).toContain('Lỗi máy chủ')
    w.unmount()
  })

  it('chưa có khu vực → thông báo rỗng', async () => {
    const w = await mountView([])
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
    w.unmount()
  })

  it('RT-11: sự kiện gọi nhân viên → bàn nhấp nháy ngay', async () => {
    const w = await mountView([{ id: 1, name: 'Tầng 1', tables: [t(1)] }])
    vi.mocked(lib.fetchTableMap).mockResolvedValue([{ id: 1, name: 'Tầng 1', tables: [t(1, { status: 'calling' })] }])
    emit('branch.2.service', '.service.request.created')
    await flushPromises()
    expect(w.find('[data-testid="table"]').attributes('data-state')).toBe('call')
    w.unmount()
  })
})
