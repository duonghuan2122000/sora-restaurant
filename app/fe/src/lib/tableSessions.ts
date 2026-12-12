import { web } from '@/lib/api'

/**
 * Giả định hợp đồng S-07/S-08 (BE chưa có khi làm S-09):
 * - GET  /branches/{b}/sessions → phiên đang mở + phiên đóng trong 10 phút gần nhất.
 * - POST /branches/{b}/sessions/{id}/close → 409 `session_has_pending_items` khi còn món Chờ xác nhận/Đang làm.
 * - POST /branches/{b}/sessions/{id}/reopen → chỉ Manager/Owner; 409 `reopen_window_expired` quá 10 phút.
 */
export interface TableSession {
  id: number
  table_name: string
  status: 'open' | 'closed'
  opened_at: string
  closed_at: string | null
  items_total: number
}

export const REOPEN_WINDOW_MS = 10 * 60 * 1000

export const fetchSessions = (branchId: number) => web<TableSession[]>(`/branches/${branchId}/sessions`)

export const closeSession = (branchId: number, id: number) =>
  web<TableSession>(`/branches/${branchId}/sessions/${id}/close`, { method: 'POST' })

export const reopenSession = (branchId: number, id: number) =>
  web<TableSession>(`/branches/${branchId}/sessions/${id}/reopen`, { method: 'POST' })

/** Chỉ Manager/Owner được mở lại, trong 10 phút kể từ lúc đóng; server vẫn kiểm tra lại. */
export function canReopen(s: TableSession, role: string | undefined, now = Date.now()): boolean {
  if (s.status !== 'closed' || !s.closed_at) return false
  if (role !== 'owner' && role !== 'manager') return false
  return now - new Date(s.closed_at).getTime() <= REOPEN_WINDOW_MS
}
