import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import StaffListView from '@/views/admin/StaffListView.vue'
import { ApiError } from '@/lib/api'
import * as staff from '@/lib/staff'
import { routes } from '@/router'
import { installAuthGuard } from '@/router/guard'
import { useAuthStore, type AuthRole } from '@/stores/auth'

vi.mock('@/lib/staff', async (orig) => {
  const actual = await orig<typeof import('@/lib/staff')>()
  return {
    ...actual,
    fetchStaff: vi.fn<typeof actual.fetchStaff>(),
    fetchBranches: vi.fn<typeof actual.fetchBranches>(),
  }
})

const fetchMock = vi.mocked(staff.fetchStaff)
const branchMock = vi.mocked(staff.fetchBranches)

const lan: staff.StaffMember = {
  id: 1,
  name: 'Lan',
  email: 'lan@sora.test',
  phone: null,
  role: 'staff',
  active: true,
  branches: [{ id: 1, code: 'q1', name: 'Sora Q1', station: null }],
}
const bep: staff.StaffMember = {
  id: 2,
  name: 'Bình',
  email: null,
  phone: '0900000002',
  role: 'kitchen',
  active: false,
  branches: [{ id: 1, code: 'q1', name: 'Sora Q1', station: 'bar' }],
}

const page = (data: staff.StaffMember[], total = data.length): staff.StaffPage => ({
  data,
  page: 1,
  per_page: 20,
  total,
})

async function mountIt() {
  setActivePinia(createPinia())
  const w = mount(StaffListView)
  await flushPromises()
  return w
}

describe('StaffListView', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    fetchMock.mockReset()
    branchMock.mockReset()
    fetchMock.mockResolvedValue(page([lan, bep]))
    branchMock.mockResolvedValue([{ id: 1, code: 'q1', name: 'Sora Q1' }])
  })
  afterEach(() => vi.useRealTimers())

  it('hiện danh sách với vai trò, chi nhánh, trạm, liên hệ và trạng thái', async () => {
    const w = await mountIt()
    const rows = w.findAll('[data-testid=staff-row]')
    expect(rows).toHaveLength(2)
    expect(rows[0]!.text()).toContain('Nhân viên phục vụ')
    expect(rows[0]!.text()).toContain('lan@sora.test')
    expect(rows[0]!.text()).toContain('Hoạt động')
    expect(rows[1]!.text()).toContain('Sora Q1 (bar)')
    expect(rows[1]!.text()).toContain('Đã khóa')
    expect(w.text()).toContain('2 nhân viên')
  })

  it('lọc theo vai trò, chi nhánh, trạng thái gửi đúng bộ lọc', async () => {
    const w = await mountIt()
    await w.find('select[aria-label="Lọc theo vai trò"]').setValue('staff')
    await flushPromises()
    expect(fetchMock).toHaveBeenLastCalledWith(expect.objectContaining({ role: 'staff', page: 1 }))
    await w.find('select[aria-label="Lọc theo chi nhánh"]').setValue(1)
    await flushPromises()
    expect(fetchMock).toHaveBeenLastCalledWith(
      expect.objectContaining({ role: 'staff', branch: 1 }),
    )
    await w.find('select[aria-label="Lọc theo trạng thái"]').setValue('false')
    await flushPromises()
    expect(fetchMock).toHaveBeenLastCalledWith(expect.objectContaining({ active: 'false' }))
  })

  it('tìm kiếm chờ debounce, gõ liên tục chỉ gọi một lần', async () => {
    const w = await mountIt()
    fetchMock.mockClear()
    const input = w.find('input[type=search]')
    await input.setValue('l')
    await input.setValue('la')
    await input.setValue('lan')
    expect(fetchMock).not.toHaveBeenCalled()
    vi.advanceTimersByTime(300)
    await flushPromises()
    expect(fetchMock).toHaveBeenCalledTimes(1)
    expect(fetchMock).toHaveBeenCalledWith(expect.objectContaining({ q: 'lan' }))
  })

  it('phân trang và quay về trang 1 khi đổi bộ lọc', async () => {
    fetchMock.mockResolvedValue(page([lan], 45))
    const w = await mountIt()
    expect(w.text()).toContain('Trang 1 / 3')
    const [prev, next] = w.findAll('nav button')
    expect(prev!.attributes('disabled')).toBeDefined()
    await next!.trigger('click')
    await flushPromises()
    expect(fetchMock).toHaveBeenLastCalledWith(expect.objectContaining({ page: 2 }))
    await w.find('select[aria-label="Lọc theo vai trò"]').setValue('kitchen')
    await flushPromises()
    expect(fetchMock).toHaveBeenLastCalledWith(expect.objectContaining({ page: 1 }))
  })

  it('không có kết quả: báo rỗng và xóa bộ lọc được', async () => {
    const w = await mountIt()
    fetchMock.mockResolvedValue(page([]))
    await w.find('select[aria-label="Lọc theo vai trò"]').setValue('manager')
    await flushPromises()
    expect(w.find('[data-testid=empty]').text()).toContain('Không có nhân viên phù hợp')
    fetchMock.mockResolvedValue(page([lan]))
    await w.find('[data-testid=empty] button').trigger('click')
    await flushPromises()
    expect(fetchMock).toHaveBeenLastCalledWith(expect.objectContaining({ role: '' }))
    expect(w.findAll('[data-testid=staff-row]')).toHaveLength(1)
  })

  it('lỗi tải: báo lỗi và thử lại được', async () => {
    fetchMock.mockRejectedValueOnce(new ApiError(0, 'Không kết nối được máy chủ.', {}))
    const w = await mountIt()
    expect(w.find('[role=alert]').text()).toContain('Không kết nối')
    await w.find('[role=alert] button').trigger('click')
    await flushPromises()
    expect(w.findAll('[data-testid=staff-row]')).toHaveLength(2)
  })

  it('lỗi tải chi nhánh không chặn danh sách', async () => {
    branchMock.mockRejectedValue(new ApiError(0, 'x', {}))
    const w = await mountIt()
    expect(w.findAll('[data-testid=staff-row]')).toHaveLength(2)
  })

  it('kết quả của yêu cầu cũ không ghi đè yêu cầu mới', async () => {
    let resolveOld!: (p: staff.StaffPage) => void
    fetchMock.mockReset()
    fetchMock.mockImplementationOnce(() => new Promise((r) => (resolveOld = r)))
    const w = mount(StaffListView)
    fetchMock.mockResolvedValueOnce(page([bep]))
    await w.find('select[aria-label="Lọc theo vai trò"]').setValue('kitchen')
    await flushPromises()
    resolveOld(page([lan]))
    await flushPromises()
    const rows = w.findAll('[data-testid=staff-row]')
    expect(rows).toHaveLength(1)
    expect(rows[0]!.text()).toContain('Bình')
  })
})

describe('quyền xem màn nhân viên', () => {
  async function visit(role: AuthRole) {
    setActivePinia(createPinia())
    const auth = useAuthStore()
    auth.user = {
      id: 1,
      name: 'U',
      email: null,
      phone: null,
      role,
      branches: [{ id: 1, code: 'q1', name: 'Q1', station: null }],
    }
    auth.init = vi.fn<() => Promise<void>>().mockResolvedValue()
    const router = createRouter({ history: createMemoryHistory(), routes })
    installAuthGuard(router)
    await router.push('/admin/staff')
    return router.currentRoute.value.path
  }

  it('owner và manager vào được', async () => {
    expect(await visit('owner')).toBe('/admin/staff')
    expect(await visit('manager')).toBe('/admin/staff')
  })

  it('staff và kitchen bị chuyển về /admin', async () => {
    expect(await visit('staff')).toBe('/admin')
    expect(await visit('kitchen')).toBe('/admin')
  })
})
