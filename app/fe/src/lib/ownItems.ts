import { web } from '@/lib/api'

/** Món riêng chi nhánh (P-04), chỉ các trường màn duyệt cần. */
export interface OwnItem {
  id: number
  name: string
  price: number
  description: string | null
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
