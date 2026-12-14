import { web } from '@/lib/api'

/**
 * Giả định hợp đồng S-10 (BE chưa có khi làm S-11):
 * - GET  /branches/{b}/order-items/ready → món `ready` chờ bưng, sắp theo ready_at tăng dần.
 * - POST /branches/{b}/order-items/{id}/serve → đánh dấu Đã phục vụ; 409 `item_not_ready` nếu món không còn ở trạng thái ready.
 */
export interface ReadyItem {
  id: number
  session_id: number
  table_name: string
  name: string
  qty: number
  note: string | null
  ready_at: string
}

export const fetchReadyItems = (branchId: number) =>
  web<ReadyItem[]>(`/branches/${branchId}/order-items/ready`)

export const serveItem = (branchId: number, id: number) =>
  web<{ id: number; status: string; served_at: string }>(`/branches/${branchId}/order-items/${id}/serve`, {
    method: 'POST',
  })
