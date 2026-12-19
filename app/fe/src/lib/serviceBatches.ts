import { web } from '@/lib/api'

/** Hợp đồng S-01: GET /branches/{b}/order-batches/pending, POST .../{id}/confirm (409 batch_not_pending | session_closed). */
export interface PendingItem {
  id: number
  name: string
  qty: number
  note: string | null
  options: unknown
}

export interface PendingBatch {
  id: number
  session_id: number
  table_name: string
  source: string
  note: string | null
  items: PendingItem[]
}

export const fetchPendingBatches = (branchId: number) =>
  web<PendingBatch[]>(`/branches/${branchId}/order-batches/pending`)

export const confirmBatch = (branchId: number, id: number) =>
  web<{ id: number; status: string; confirmed_by: number; items_cooking: number }>(
    `/branches/${branchId}/order-batches/${id}/confirm`,
    { method: 'POST' },
  )

/** Hợp đồng S-03: PATCH .../{id} — qty chỉ giảm (0 = bỏ món), không bỏ hết món. */
export interface BatchPatch {
  note?: string | null
  items?: { id: number; qty?: number; note?: string | null }[]
}

export const updateBatch = (branchId: number, id: number, body: BatchPatch) =>
  web<{ id: number; note: string | null; items: { id: number; qty: number; note: string | null; line_total: number }[] }>(
    `/branches/${branchId}/order-batches/${id}`,
    { method: 'PATCH', body: JSON.stringify(body) },
  )

/** Gợi ý lý do hủy món theo BR-09; server nhận lý do tự do tối đa 500 ký tự (S-05). */
export const CANCEL_REASONS = ['Khách đổi ý', 'Làm sai', 'Hết nguyên liệu'] as const
export const CANCEL_REASON_MAX = 500

/** Kiểm tra lý do ở client (server vẫn là chốt cuối): trả thông báo lỗi hoặc null. */
export function validateCancelReason(reason: string, required: boolean): string | null {
  const trimmed = reason.trim()
  if (required && !trimmed) return 'Hủy món đang làm phải nhập lý do.'
  if (trimmed.length > CANCEL_REASON_MAX) return `Lý do tối đa ${CANCEL_REASON_MAX} ký tự.`
  return null
}

/** Hợp đồng S-05: POST .../order-items/{id}/cancel, body `{reason?}` — bắt buộc lý do với món đang làm. */
export interface CancelledItem {
  id: number
  status: string
  cancel_reason: string | null
  cancelled_by: number
}

export const cancelItem = (branchId: number, itemId: number, reason?: string | null) => {
  const trimmed = reason?.trim()
  return web<CancelledItem>(`/branches/${branchId}/order-items/${itemId}/cancel`, {
    method: 'POST',
    body: JSON.stringify(trimmed ? { reason: trimmed } : {}),
  })
}
