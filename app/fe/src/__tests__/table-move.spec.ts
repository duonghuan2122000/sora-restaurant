import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import TableMapView from '@/views/admin/TableMapView.vue'
import { ApiError } from '@/lib/api'
import * as map from '@/lib/tableMap'
import * as mv from '@/lib/tableMove'
import { useAuthStore } from '@/stores/auth'

vi.mock('@/lib/echo', () => import('./fixtures/echo'))

vi.mock('@/lib/tableMap', async (orig) => {
  const actual = await orig<typeof import('@/lib/tableMap')>()
  return { ...actual, fetchTableMap: vi.fn<typeof actual.fetchTableMap>() }
})
vi.mock('@/lib/tableMove', async (orig) => {
  const actual = await orig<typeof import('@/lib/tableMove')>()
  return { ...actual, moveSession: vi.fn<typeof actual.moveSession>(), mergeSession: vi.fn<typeof actual.mergeSession>(),
    openSession: vi.fn<typeof actual.openSession>(),
  }
})

const t = (id: number, status: map.TableStatus): map.MapTable => ({
  id, name: `B0${id}`, seats: 4, status, session_id: status === 'empty' ? null : id * 10,
  opened_at: null, seated_minutes: status === 'empty' ? null : 5, items_count: 1,
})
const areas: map.MapArea[] = [{ id: 1, name: 'T1', tables: [t(1, 'occupied'), t(2, 'empty'), t(3, 'calling'), t(4, 'empty')] }]

let lastRouter: ReturnType<typeof createRouter>

async function mountView() {
  setActivePinia(createPinia())
  vi.mocked(map.fetchTableMap).mockResolvedValue(areas)
  useAuthStore().user = {
    id: 1, name: 'U', email: null, phone: null, role: 'staff',
    branches: [{ id: 2, code: 'q1', name: 'Q1', station: null }],
  }
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/admin/table-map', name: 'admin-table-map', component: TableMapView },
      { path: '/admin/sessions/:id/order', name: 'admin-session-order', component: { template: '<p/>' } },
    ],
  })
  await router.push({ name: 'admin-table-map' })
  lastRouter = router
  const w = mount(TableMapView, { global: { plugins: [router] } })
  await flushPromises()
  return w
}

describe('chuyển bàn', () => {
  it('emptyTables chỉ lấy bàn trống', () => {
    expect(mv.emptyTables(areas).map((x) => x.id)).toEqual([2, 4])
  })

  it('chỉ bàn có phiên có nút; chọn bàn trống rồi gọi API và tải lại', async () => {
    vi.mocked(mv.moveSession).mockResolvedValue({})
    const w = await mountView()
    expect(w.findAll('[data-testid="move-btn"]')).toHaveLength(2)
    await w.find('[data-testid="move-btn"]').trigger('click')
    const opts = w.findAll('[data-testid="move-target"] option').map((o) => o.text())
    expect(opts).toEqual(['Chọn bàn', 'B02', 'B04'])
    await w.find('[data-testid="move-target"]').setValue(4)
    await w.find('[data-testid="move-confirm"]').trigger('click')
    await flushPromises()
    expect(mv.moveSession).toHaveBeenCalledWith(2, 10, 4)
    expect(map.fetchTableMap).toHaveBeenCalledTimes(2)
    expect(w.find('[data-testid="move-panel"]').exists()).toBe(false)
  })

  it('lỗi 409 hiện thông báo và giữ hộp chọn', async () => {
    vi.mocked(mv.moveSession).mockRejectedValue(new ApiError(409, 'Bàn đích không còn trống.'))
    const w = await mountView()
    await w.find('[data-testid="move-btn"]').trigger('click')
    await w.find('[data-testid="move-target"]').setValue(2)
    await w.find('[data-testid="move-confirm"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="move-panel"]').text()).toContain('Bàn đích không còn trống.')
  })
})

describe('gộp bàn', () => {
  it('nguồn là bàn có phiên khác bàn đích; gọi API với id phiên đích rồi tải lại', async () => {
    vi.mocked(mv.mergeSession).mockResolvedValue({})
    const w = await mountView()
    await w.find('[data-testid="merge-btn"]').trigger('click')
    expect(w.findAll('[data-testid="merge-source"] option').map((o) => o.text())).toEqual(['Chọn bàn', 'B03'])
    await w.find('[data-testid="merge-source"]').setValue(3)
    await w.find('[data-testid="merge-confirm"]').trigger('click')
    await flushPromises()
    expect(mv.mergeSession).toHaveBeenCalledWith(2, 10, 30)
    expect(w.find('[data-testid="merge-panel"]').exists()).toBe(false)
  })

  it('lỗi 409 hiện thông báo và giữ hộp chọn', async () => {
    vi.mocked(mv.mergeSession).mockRejectedValue(new ApiError(409, 'Phiên đã đóng.'))
    const w = await mountView()
    await w.find('[data-testid="merge-btn"]').trigger('click')
    await w.find('[data-testid="merge-source"]').setValue(3)
    await w.find('[data-testid="merge-confirm"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="merge-panel"]').text()).toContain('Phiên đã đóng.')
  })
})

describe('thêm món hộ khách (S-15)', () => {
  it('bàn có phiên có nút Thêm món mở màn thêm món của đúng phiên', async () => {
    vi.mocked(map.fetchTableMap).mockClear()
    const w = await mountView()
    const btns = w.findAll('[data-testid="add-items"]')
    expect(btns).toHaveLength(2) // 2 bàn có khách, bàn trống không có
    await btns[0]!.trigger('click')
    await flushPromises()
    expect(lastRouter.currentRoute.value.name).toBe('admin-session-order')
    expect(lastRouter.currentRoute.value.params.id).toBe('10')
  })
})

describe('mở bàn', () => {
  beforeEach(() => vi.mocked(map.fetchTableMap).mockClear())

  it('chỉ bàn trống có nút; bấm gọi API rồi tải lại', async () => {
    vi.mocked(mv.openSession).mockResolvedValue({})
    const w = await mountView()
    expect(w.findAll('[data-testid="open-btn"]')).toHaveLength(2)
    await w.find('[data-testid="open-btn"]').trigger('click')
    await flushPromises()
    expect(mv.openSession).toHaveBeenCalledWith(2, 2)
    expect(map.fetchTableMap).toHaveBeenCalledTimes(2)
  })

  it('lỗi 409 hiện thông báo và vẫn tải lại sơ đồ', async () => {
    vi.mocked(mv.openSession).mockRejectedValue(new ApiError(409, 'Bàn đang có khách.'))
    const w = await mountView()
    await w.find('[data-testid="open-btn"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="open-error"]').text()).toContain('Bàn đang có khách.')
    expect(map.fetchTableMap).toHaveBeenCalledTimes(2)
  })
})
