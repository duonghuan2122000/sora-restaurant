import { web } from '@/lib/api'
import type { MapArea, MapTable } from '@/lib/tableMap'

/**
 * Giả định hợp đồng S-16 (BE chưa có khi làm S-17):
 * - POST /branches/{b}/sessions/{id}/move, body `{table_id}` → chuyển phiên sang bàn đích.
 * - 409/422 khi bàn đích không trống hoặc khác chi nhánh.
 */
export const moveSession = (branchId: number, sessionId: number, tableId: number) =>
  web<unknown>(`/branches/${branchId}/sessions/${sessionId}/move`, { method: 'POST', body: JSON.stringify({ table_id: tableId }) })

/** Bàn đích hợp lệ: chỉ bàn trống (server vẫn kiểm tra lại). */
export const emptyTables = (areas: MapArea[]): MapTable[] =>
  areas.flatMap((a) => a.tables.filter((t) => t.status === 'empty'))

/** Gộp phiên nguồn vào phiên ĐÍCH (S-18): 422 `source_session_id` khi trùng/khác chi nhánh, 409 `session_closed`. */
export const mergeSession = (branchId: number, targetSessionId: number, sourceSessionId: number) =>
  web<unknown>(`/branches/${branchId}/sessions/${targetSessionId}/merge`, {
    method: 'POST',
    body: JSON.stringify({ source_session_id: sourceSessionId }),
  })

/** Bàn nguồn hợp lệ: bàn đang có phiên, khác bàn đích. */
export const mergeSources = (areas: MapArea[], target: MapTable): MapTable[] =>
  areas.flatMap((a) => a.tables.filter((t) => t.session_id !== null && t.id !== target.id))

/** Mở bàn thủ công (S-14): 201 phiên mới; 409 `table_has_open_session` | `table_inactive`, 404 bàn không thuộc chi nhánh. */
export const openSession = (branchId: number, tableId: number) =>
  web<unknown>(`/branches/${branchId}/tables/${tableId}/open-session`, { method: 'POST' })
