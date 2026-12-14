import { web } from '@/lib/api'

/**
 * Giả định hợp đồng S-12 (BE chưa có khi làm S-13):
 * - GET /branches/{b}/table-map → [{ id, name, tables: [{ id, name, status, opened_at, items_total,
 *   has_call, has_pending }] }]; `status` là 'free' | 'occupied'; `opened_at` null khi bàn trống;
 *   `has_call` = có yêu cầu gọi nhân viên chưa xử lý; `has_pending` = có đợt món chờ xác nhận.
 */
export interface MapTable {
  id: number
  name: string
  status: 'free' | 'occupied'
  opened_at: string | null
  items_total: number
  has_call: boolean
  has_pending: boolean
}

export interface MapArea {
  id: number
  name: string
  tables: MapTable[]
}

export type TableState = 'free' | 'occupied' | 'pending' | 'call'

export const STATE_LABEL: Record<TableState, string> = {
  free: 'Trống',
  occupied: 'Có khách',
  pending: 'Chờ xác nhận',
  call: 'Gọi nhân viên',
}

export const fetchTableMap = (branchId: number) => web<MapArea[]>(`/branches/${branchId}/table-map`)

/** Ưu tiên hiển thị: gọi nhân viên > chờ xác nhận > có khách > trống. */
export function tableState(t: MapTable): TableState {
  if (t.status === 'free') return 'free'
  if (t.has_call) return 'call'
  if (t.has_pending) return 'pending'
  return 'occupied'
}

/** Thời gian ngồi dạng "1 giờ 05 phút" / "12 phút". */
export function sittingText(openedAt: string | null, now = Date.now()): string {
  if (!openedAt) return ''
  const m = Math.max(0, Math.floor((now - new Date(openedAt).getTime()) / 60000))
  return m < 60 ? `${m} phút` : `${Math.floor(m / 60)} giờ ${String(m % 60).padStart(2, '0')} phút`
}
