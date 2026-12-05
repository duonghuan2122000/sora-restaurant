import { web } from '@/lib/api'
import type { AuthBranch, AuthRole } from '@/stores/auth'

/** Nhân viên theo hợp đồng A-07. */
export interface StaffMember {
  id: number
  name: string
  email: string | null
  phone: string | null
  role: AuthRole
  active: boolean
  branches: AuthBranch[]
}

export interface StaffPage {
  data: StaffMember[]
  page: number
  per_page: number
  total: number
}

export type StaffRole = Exclude<AuthRole, 'owner'>
export type ActiveFilter = '' | 'true' | 'false'

export interface StaffFilters {
  role: '' | StaffRole
  branch: '' | number
  active: ActiveFilter
  q: string
  page: number
}

export const ROLE_LABELS: Record<AuthRole, string> = {
  owner: 'Chủ chuỗi',
  manager: 'Quản lý chi nhánh',
  staff: 'Nhân viên phục vụ',
  kitchen: 'Bếp',
}

export const FILTER_ROLES: StaffRole[] = ['manager', 'staff', 'kitchen']

export const emptyFilters = (): StaffFilters => ({
  role: '',
  branch: '',
  active: '',
  q: '',
  page: 1,
})

/** Chuỗi truy vấn: bỏ bộ lọc rỗng, trang 1 là mặc định nên không gửi. */
export function buildStaffQuery(filters: StaffFilters): string {
  const params = new URLSearchParams()
  if (filters.role) params.set('role', filters.role)
  if (filters.branch !== '') params.set('branch', String(filters.branch))
  if (filters.active) params.set('active', filters.active)
  const q = filters.q.trim()
  if (q) params.set('q', q)
  if (filters.page > 1) params.set('page', String(filters.page))
  const text = params.toString()
  return text ? `?${text}` : ''
}

export function fetchStaff(filters: StaffFilters): Promise<StaffPage> {
  return web<StaffPage>(`/users${buildStaffQuery(filters)}`)
}

/** Chi nhánh người dùng được xem (Owner: tất cả; Manager: được giao). */
export interface BranchOption {
  id: number
  code: string
  name: string
}

export async function fetchBranches(): Promise<BranchOption[]> {
  const res = await web<BranchOption[] | { data: BranchOption[] }>('/branches')
  return Array.isArray(res) ? res : res.data
}

/** Trạm của nhân viên bếp (A-08). */
export const STATIONS = ['kitchen', 'bar', 'counter'] as const
export type Station = (typeof STATIONS)[number]
export const STATION_LABELS: Record<Station, string> = {
  kitchen: 'Bếp',
  bar: 'Bar',
  counter: 'Quầy',
}

/** Dữ liệu form tạo/sửa nhân viên. */
export interface StaffInput {
  name: string
  email: string
  phone: string
  password: string
  role: StaffRole
  branches: number[]
  station: '' | Station
}

export const emptyStaffInput = (): StaffInput => ({
  name: '',
  email: '',
  phone: '',
  password: '',
  role: 'staff',
  branches: [],
  station: '',
})

/** Điền form sửa từ nhân viên hiện có. */
export function staffToInput(m: StaffMember): StaffInput {
  return {
    name: m.name,
    email: m.email ?? '',
    phone: m.phone ?? '',
    password: '',
    role: m.role === 'owner' ? 'staff' : m.role,
    branches: m.branches.map((b) => b.id),
    station: (m.branches[0]?.station as Station | null) ?? '',
  }
}

export const MIN_PASSWORD = 8

/** Kiểm tra nhanh phía client (tên trường khớp lỗi của máy chủ). Rỗng = hợp lệ. */
export function validateStaff(
  input: StaffInput,
  mode: 'create' | 'edit',
): Record<string, string[]> {
  const errors: Record<string, string[]> = {}
  if (!input.name.trim()) errors.name = ['Vui lòng nhập tên.']
  if (!input.email.trim() && !input.phone.trim()) {
    errors.email = ['Cần có email hoặc số điện thoại.']
  }
  if (mode === 'create' && input.password.length < MIN_PASSWORD) {
    errors.password = [`Mật khẩu tối thiểu ${MIN_PASSWORD} ký tự.`]
  }
  if (input.branches.length === 0) errors.branches = ['Chọn ít nhất một chi nhánh.']
  if (input.role === 'kitchen') {
    if (input.branches.length > 1) errors.branches = ['Nhân viên bếp chỉ làm một chi nhánh.']
    if (!input.station) errors.stations = ['Cần chọn trạm cho nhân viên bếp.']
  }
  return errors
}

/** Nội dung gửi máy chủ; chỉ gửi `stations` khi là bếp. */
export function buildStaffPayload(
  input: StaffInput,
  mode: 'create' | 'edit',
  canChangeRole = true,
): Record<string, unknown> {
  const payload: Record<string, unknown> = {
    name: input.name.trim(),
    email: input.email.trim() || null,
    phone: input.phone.trim() || null,
    branches: input.branches,
  }
  if (mode === 'create') payload.password = input.password
  if (mode === 'create' || canChangeRole) payload.role = input.role
  if (input.role === 'kitchen' && input.station && input.branches[0] !== undefined) {
    payload.stations = [{ branch_id: input.branches[0], station: input.station }]
  } else if (mode === 'edit') {
    payload.stations = []
  }
  return payload
}

/** Người thao tác có được khóa/đặt lại mật khẩu/sửa người này không (FE chỉ để tiện dụng). */
export function canManage(
  actor: { id: number; role: AuthRole } | null,
  target: StaffMember,
): boolean {
  if (!actor || target.role === 'owner' || target.id === actor.id) return false
  if (actor.role === 'owner') return true
  return actor.role === 'manager' && (target.role === 'staff' || target.role === 'kitchen')
}

export function createStaff(input: StaffInput): Promise<StaffMember> {
  return web<StaffMember>('/users', {
    method: 'POST',
    body: JSON.stringify(buildStaffPayload(input, 'create')),
  })
}

export function updateStaff(
  id: number,
  input: StaffInput,
  canChangeRole: boolean,
): Promise<StaffMember> {
  return web<StaffMember>(`/users/${id}`, {
    method: 'PATCH',
    body: JSON.stringify(buildStaffPayload(input, 'edit', canChangeRole)),
  })
}

export function setStaffActive(id: number, active: boolean): Promise<StaffMember> {
  return web<StaffMember>(`/users/${id}/${active ? 'activate' : 'deactivate'}`, {
    method: 'POST',
  })
}

export function resetStaffPassword(id: number, password: string): Promise<StaffMember> {
  return web<StaffMember>(`/users/${id}/password`, {
    method: 'POST',
    body: JSON.stringify({ password }),
  })
}
