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
}

export const STATUS_LABELS: Record<string, string> = {
  active: 'Đang hoạt động',
  closed: 'Tạm đóng',
  inactive: 'Ngừng hoạt động',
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
