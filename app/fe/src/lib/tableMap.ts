import { web } from '@/lib/api'

/** Hợp đồng S-12: GET /branches/{b}/table-map; `seated_minutes` do server tính, `items_count` = số lượng món chưa hủy. */
export type TableStatus = 'empty' | 'occupied' | 'pending_confirm' | 'calling'

export interface MapTable {
  id: number
  name: string
  seats: number
  status: TableStatus
  session_id: number | null
  opened_at: string | null
  seated_minutes: number | null
  items_count: number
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

/** Server đã xếp ưu tiên (gọi nhân viên > chờ xác nhận > có khách > trống). */
const STATE_OF: Record<TableStatus, TableState> = {
  empty: 'free',
  occupied: 'occupied',
  pending_confirm: 'pending',
  calling: 'call',
}
export const tableState = (t: MapTable): TableState => STATE_OF[t.status]

/** Thời gian ngồi dạng "1 giờ 05 phút" / "12 phút". */
export function sittingText(minutes: number | null): string {
  if (minutes === null) return ''
  return minutes < 60 ? `${minutes} phút` : `${Math.floor(minutes / 60)} giờ ${String(minutes % 60).padStart(2, '0')} phút`
}
