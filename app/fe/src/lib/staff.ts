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
