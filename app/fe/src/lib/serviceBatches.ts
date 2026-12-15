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
