import { web } from '@/lib/api'
import { buildMenuItemPayload, type MenuItem, type MenuItemInput } from '@/lib/menuItems'

/** Món riêng chi nhánh (P-02/P-04): trường như món chung, thêm trạng thái duyệt. */
export interface OwnItem extends MenuItem {
  approval_status: 'draft' | 'pending' | 'approved' | 'rejected'
  reject_reason: string | null
}

export function fetchOwnItems(branchId: number): Promise<OwnItem[]> {
  return web<OwnItem[]>(`/branches/${branchId}/own-items`)
}

export function approveOwnItem(branchId: number, id: number): Promise<OwnItem> {
  return web<OwnItem>(`/branches/${branchId}/own-items/${id}/approve`, { method: 'POST' })
}

/** Lý do bắt buộc (1–500 ký tự); BE trả 422 `reason` nếu thiếu. */
export function rejectOwnItem(branchId: number, id: number, reason: string): Promise<OwnItem> {
  return web<OwnItem>(`/branches/${branchId}/own-items/${id}/reject`, {
    method: 'POST',
    body: JSON.stringify({ reason }),
  })
}

/** Tạo Nháp (không có `id`) hoặc sửa món Nháp/Từ chối. */
export function saveOwnItem(branchId: number, input: MenuItemInput, id?: number): Promise<OwnItem> {
  return web<OwnItem>(`/branches/${branchId}/own-items${id === undefined ? '' : `/${id}`}`, {
    method: id === undefined ? 'POST' : 'PUT',
    body: JSON.stringify(buildMenuItemPayload(input)),
  })
}

export function submitOwnItem(branchId: number, id: number): Promise<OwnItem> {
  return web<OwnItem>(`/branches/${branchId}/own-items/${id}/submit`, { method: 'POST' })
}
