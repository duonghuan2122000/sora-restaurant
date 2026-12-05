import { beforeEach, describe, expect, it, vi } from 'vitest'
import * as client from '@/lib/api'
import * as staff from '@/lib/staff'
import { buildStaffQuery, emptyFilters, fetchBranches, fetchStaff } from '@/lib/staff'

vi.mock('@/lib/api', async (orig) => {
  const actual = await orig<typeof import('@/lib/api')>()
  return { ...actual, web: vi.fn<typeof actual.web>() }
})

const webMock = vi.mocked(client.web)

describe('buildStaffQuery', () => {
  it('bộ lọc rỗng: không có tham số', () => {
    expect(buildStaffQuery(emptyFilters())).toBe('')
  })
  it('gom đủ tham số, bỏ khoảng trắng thừa, trang 1 không gửi', () => {
    const q = buildStaffQuery({ role: 'staff', branch: 2, active: 'false', q: ' lan ', page: 1 })
    expect(q).toBe('?role=staff&branch=2&active=false&q=lan')
  })
  it('trang > 1 được gửi', () => {
    expect(buildStaffQuery({ ...emptyFilters(), page: 3 })).toBe('?page=3')
  })
})

describe('gọi API', () => {
  beforeEach(() => webMock.mockReset())

  it('fetchStaff gọi GET /users kèm bộ lọc', async () => {
    webMock.mockResolvedValue({ data: [], page: 1, per_page: 20, total: 0 })
    await fetchStaff({ ...emptyFilters(), role: 'kitchen' })
    expect(webMock).toHaveBeenCalledWith('/users?role=kitchen')
  })
  it('fetchBranches nhận mảng hoặc {data}', async () => {
    webMock.mockResolvedValueOnce([{ id: 1, code: 'a', name: 'A' }])
    expect(await fetchBranches()).toHaveLength(1)
    webMock.mockResolvedValueOnce({ data: [{ id: 2, code: 'b', name: 'B' }] })
    expect((await fetchBranches())[0]!.id).toBe(2)
    expect(webMock).toHaveBeenCalledWith('/branches')
  })
})

describe('A-11: form nhân viên', () => {
  const base = (): staff.StaffInput => ({
    ...staff.emptyStaffInput(),
    name: 'An',
    email: 'an@sora.test',
    password: 'matkhau123',
    branches: [1],
  })
  const member = (over: Partial<staff.StaffMember>): staff.StaffMember => ({
    id: 5,
    name: 'X',
    email: null,
    phone: null,
    role: 'staff',
    active: true,
    branches: [],
    ...over,
  })

  it('validateStaff: hợp lệ thì rỗng', () => {
    expect(staff.validateStaff(base(), 'create')).toEqual({})
  })

  it('validateStaff: thiếu tên, liên hệ, mật khẩu ngắn, thiếu chi nhánh', () => {
    const e = staff.validateStaff({ ...staff.emptyStaffInput(), password: 'ngan' }, 'create')
    expect(Object.keys(e).sort()).toEqual(['branches', 'email', 'name', 'password'])
  })

  it('validateStaff: sửa không đòi mật khẩu; bếp cần trạm và một chi nhánh', () => {
    expect(staff.validateStaff({ ...base(), password: '' }, 'edit')).toEqual({})
    const e = staff.validateStaff({ ...base(), role: 'kitchen', branches: [1, 2] }, 'edit')
    expect(e.stations).toBeDefined()
    expect(e.branches).toBeDefined()
  })

  it('buildStaffPayload: chỉ gửi stations khi là bếp', () => {
    expect(staff.buildStaffPayload(base(), 'create')).not.toHaveProperty('stations')
    const k = staff.buildStaffPayload({ ...base(), role: 'kitchen', station: 'bar' }, 'create')
    expect(k.stations).toEqual([{ branch_id: 1, station: 'bar' }])
  })

  it('buildStaffPayload: sửa không gửi mật khẩu; Manager không gửi vai trò', () => {
    const p = staff.buildStaffPayload(base(), 'edit', false)
    expect(p).not.toHaveProperty('password')
    expect(p).not.toHaveProperty('role')
    expect(p.stations).toEqual([])
  })

  it('canManage theo vai trò', () => {
    const owner = { id: 1, role: 'owner' as const }
    const mgr = { id: 2, role: 'manager' as const }
    expect(staff.canManage(owner, member({ role: 'manager' }))).toBe(true)
    expect(staff.canManage(owner, member({ role: 'owner' }))).toBe(false)
    expect(staff.canManage(owner, member({ id: 1, role: 'staff' }))).toBe(false)
    expect(staff.canManage(mgr, member({ role: 'manager' }))).toBe(false)
    expect(staff.canManage(mgr, member({ role: 'kitchen' }))).toBe(true)
    expect(staff.canManage(null, member({}))).toBe(false)
  })
})

describe('A-11: gọi API', () => {
  beforeEach(() => webMock.mockReset())

  it('tạo, sửa, khóa, mở khóa, đặt lại mật khẩu gọi đúng đường dẫn', async () => {
    webMock.mockResolvedValue({} as never)
    const input = {
      ...staff.emptyStaffInput(),
      name: 'An',
      email: 'a@b.c',
      password: '12345678',
      branches: [1],
    }
    await staff.createStaff(input)
    await staff.updateStaff(7, input, true)
    await staff.setStaffActive(7, false)
    await staff.setStaffActive(7, true)
    await staff.resetStaffPassword(7, 'matkhaumoi')
    const calls = webMock.mock.calls.map(([path, init]) => [path, init?.method])
    expect(calls).toEqual([
      ['/users', 'POST'],
      ['/users/7', 'PATCH'],
      ['/users/7/deactivate', 'POST'],
      ['/users/7/activate', 'POST'],
      ['/users/7/password', 'POST'],
    ])
    expect(JSON.parse(String(webMock.mock.calls[4]![1]!.body))).toEqual({ password: 'matkhaumoi' })
  })
})
