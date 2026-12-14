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
