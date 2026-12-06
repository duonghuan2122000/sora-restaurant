import { web } from '@/lib/api'

/** Chi nhánh theo hợp đồng B-03. */
export interface Branch {
  id: number
  code: string
  name: string
  address: string | null
  phone: string | null
  status: string
  ordering_enabled: boolean
  auto_confirm: boolean
  kitchen_alert_minutes: number
}

export const STATUS_LABELS: Record<string, string> = {
  active: 'Đang hoạt động',
  paused: 'Tạm đóng',
  closed: 'Đã đóng',
}

export const statusLabel = (status: string): string => STATUS_LABELS[status] ?? status

/** Dữ liệu form tạo/sửa chi nhánh. */
export interface BranchInput {
  code: string
  name: string
  address: string
  phone: string
}

export const emptyBranchInput = (): BranchInput => ({ code: '', name: '', address: '', phone: '' })

export const branchToInput = (b: Branch): BranchInput => ({
  code: b.code,
  name: b.name,
  address: b.address ?? '',
  phone: b.phone ?? '',
})

const CODE_RE = /^[a-z0-9]+(-[a-z0-9]+)*$/
const PHONE_RE = /^\+?\d{8,15}$/

/** Kiểm tra nhanh phía client (tên trường khớp lỗi của máy chủ). Rỗng = hợp lệ. */
export function validateBranch(input: BranchInput): Record<string, string[]> {
  const errors: Record<string, string[]> = {}
  const code = input.code.trim()
  if (!code) errors.code = ['Vui lòng nhập mã chi nhánh.']
  else if (code.length < 3 || code.length > 50) errors.code = ['Mã chi nhánh dài 3–50 ký tự.']
  else if (!CODE_RE.test(code)) {
    errors.code = ['Mã chỉ gồm chữ thường a–z, số 0–9, dấu gạch ngang; không bắt đầu/kết thúc bằng gạch ngang.']
  }
  const name = input.name.trim()
  if (!name) errors.name = ['Vui lòng nhập tên chi nhánh.']
  else if (name.length > 100) errors.name = ['Tên chi nhánh tối đa 100 ký tự.']
  if (input.address.trim().length > 255) errors.address = ['Địa chỉ tối đa 255 ký tự.']
  const phone = input.phone.trim()
  if (phone && !PHONE_RE.test(phone.replace(/[\s.-]/g, ''))) {
    errors.phone = ['Số điện thoại gồm 8–15 chữ số (cho phép + ở đầu).']
  }
  return errors
}

/** Nội dung gửi máy chủ; ô trống gửi `null` (nghĩa là xóa). */
export function buildBranchPayload(input: BranchInput): Record<string, unknown> {
  return {
    code: input.code.trim(),
    name: input.name.trim(),
    address: input.address.trim() || null,
    phone: input.phone.trim().replace(/[\s.-]/g, '') || null,
  }
}

export async function fetchBranchList(): Promise<Branch[]> {
  const res = await web<Branch[] | { data: Branch[] }>('/branches')
  return Array.isArray(res) ? res : res.data
}

export function createBranch(input: BranchInput): Promise<Branch> {
  return web<Branch>('/branches', { method: 'POST', body: JSON.stringify(buildBranchPayload(input)) })
}

export function updateBranch(id: number, input: BranchInput): Promise<Branch> {
  return web<Branch>(`/branches/${id}`, {
    method: 'PUT',
    body: JSON.stringify(buildBranchPayload(input)),
  })
}

/** Cấu hình vận hành chi nhánh (B-07). */
export interface BranchSettings {
  ordering_enabled: boolean
  auto_confirm: boolean
  kitchen_alert_minutes: number
}

export const KITCHEN_ALERT_MIN = 1
export const KITCHEN_ALERT_MAX = 240

export function fetchBranchSettings(id: number): Promise<BranchSettings> {
  return web<BranchSettings>(`/branches/${id}/settings`)
}

export function saveBranchSettings(id: number, settings: BranchSettings): Promise<BranchSettings> {
  return web<BranchSettings>(`/branches/${id}/settings`, {
    method: 'PUT',
    body: JSON.stringify(settings),
  })
}

/** Kiểm tra nhanh phía client. Rỗng = hợp lệ. */
export function validateBranchSettings(settings: BranchSettings): Record<string, string[]> {
  const errors: Record<string, string[]> = {}
  const n = settings.kitchen_alert_minutes
  if (!Number.isInteger(n) || n < KITCHEN_ALERT_MIN || n > KITCHEN_ALERT_MAX) {
    errors.kitchen_alert_minutes = ['Ngưỡng cảnh báo bếp phải từ 1 đến 240 phút.']
  }
  return errors
}

/** Tạm đóng (BR-16: 409 khi còn phiên bàn mở) / mở lại chi nhánh (B-08), chỉ Owner. */
export const pauseBranch = (id: number): Promise<Branch> =>
  web<Branch>(`/branches/${id}/pause`, { method: 'POST' })

export const reopenBranch = (id: number): Promise<Branch> =>
  web<Branch>(`/branches/${id}/reopen`, { method: 'POST' })
