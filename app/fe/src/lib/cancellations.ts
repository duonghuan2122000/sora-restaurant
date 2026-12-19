import { web } from '@/lib/api'

/** Một dòng của báo cáo hủy món (R-06). */
export interface Cancellation {
  id: number
  item_name: string
  table_name: string
  qty: number
  value: number
  reason: string | null
  cancelled_by: string | null
  /** Giờ VN `YYYY-MM-DD HH:MM`. */
  cancelled_at: string
  cooked: boolean
}

export interface CancellationReport {
  branch_name: string
  page: number
  last_page: number
  lines: number
  qty: number
  value: number
  items: Cancellation[]
}

export function fetchCancellations(
  branchId: number,
  q: { from: string; to: string; page: number },
): Promise<CancellationReport> {
  const p = new URLSearchParams({ from: q.from, to: q.to, page: String(q.page) })
  return web<CancellationReport>(`/branches/${branchId}/reports/cancellations?${p}`)
}
