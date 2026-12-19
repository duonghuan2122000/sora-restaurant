import { api } from '@/lib/api'
import type { CartLine } from '@/stores/cart'

export interface CreatedOrder {
  id: number
  status: string
  replayed: boolean
}

/** Gửi lượt gọi (H-03). Cùng `key` gửi lại (mạng chập chờn) chỉ tạo 1 lượt (BR-03). */
export function submitOrder(
  token: string,
  key: string,
  lines: CartLine[],
  seenPrices: Record<string, number> = {},
): Promise<CreatedOrder> {
  return api<CreatedOrder>(`/customer/sessions/${encodeURIComponent(token)}/orders`, {
    method: 'POST',
    body: JSON.stringify({
      idempotency_key: key,
      lines: lines.map((l) => ({
        item_id: l.itemId,
        qty: l.qty,
        option_ids: l.toppingIds,
        note: l.note || undefined,
        seen_price: seenPrices[l.key],
      })),
    }),
  })
}

export type LineIssue =
  | { kind: 'price_changed'; old: number; new: number }
  | { kind: 'blocked'; text: string }

/** Đọc lỗi 422 theo dòng (`line_<chỉ số>` → mã của H-03) thành lỗi theo khóa dòng giỏ (BR-01, BR-02, BR-08). */
export function parseLineIssues(errors: Record<string, string[]>, lines: CartLine[]): Record<string, LineIssue> {
  const out: Record<string, LineIssue> = {}
  for (const [field, codes] of Object.entries(errors)) {
    const m = /^line_(\d+)$/.exec(field)
    const line = m ? lines[Number(m[1])] : undefined
    const code = codes[0]
    if (!line || !code) continue
    const [kind, a, b] = code.split(':')
    if (kind === 'price_changed') out[line.key] = { kind: 'price_changed', old: Number(a), new: Number(b) }
    else if (kind === 'sold_out') out[line.key] = { kind: 'blocked', text: 'Món vừa hết' }
    else if (kind === 'outside_window') out[line.key] = { kind: 'blocked', text: `Chỉ bán từ ${a} đến ${b}` }
    else if (kind === 'unavailable') out[line.key] = { kind: 'blocked', text: 'Món không còn bán' }
    else out[line.key] = { kind: 'blocked', text: 'Dòng này không hợp lệ, vui lòng bỏ món' }
  }
  return out
}

// Hợp đồng H-06: GET /customer/sessions/{token}/orders (BE đã có, khớp handlers/orders.rs).
export interface OrderItem {
  id: number
  name: string
  unit_price: number
  qty: number
  note: string | null
  line_total: number
  status: string
  cancel_reason: string | null
}
export interface OrderBatch {
  id: number
  status: string
  created_at: string
  items: OrderItem[]
}
export interface SessionOrders {
  session: { status: string; table_id?: number; table_name?: string; merged_table_ids?: number[] }
  batches: OrderBatch[]
  total: number
}

export function fetchSessionOrders(token: string): Promise<SessionOrders> {
  return api<SessionOrders>(`/customer/sessions/${encodeURIComponent(token)}/orders`)
}

export interface CancelledItem {
  id: number
  status: string
  cancel_reason: string
}

/** Khách tự hủy món còn Chờ xác nhận (H-08); từ Đang làm trở đi BE trả 409 `item_not_cancellable`. */
export function cancelOrderItem(token: string, itemId: number): Promise<CancelledItem> {
  return api<CancelledItem>(`/customer/sessions/${encodeURIComponent(token)}/items/${itemId}/cancel`, {
    method: 'POST',
  })
}

/** RT-06: payload sự kiện `OrderItemStatusChanged` trên kênh công khai `session.{token}`. */
export interface ItemStatusEvent {
  item_id: number
  batch_id: number
  status: string
  cancel_reason: string | null
}

/**
 * Áp trạng thái món mới từ sự kiện realtime vào dữ liệu đang hiển thị (tại chỗ, không gọi API).
 * Trả false nếu không có món (bỏ qua an toàn). Món đã hủy không bị trừ tổng lần nữa nên sự kiện lặp vẫn đúng.
 */
export function applyItemStatus(data: SessionOrders, e: ItemStatusEvent): boolean {
  const item = data.batches.flatMap((b) => b.items).find((i) => i.id === e.item_id)
  if (!item) return false
  if (item.status !== 'cancelled' && e.status === 'cancelled') data.total -= item.line_total
  item.status = e.status
  item.cancel_reason = e.cancel_reason
  return true
}

/** RT-07: payload sự kiện `TableSessionMoved` trên kênh `session.{token}` (`TableSessionClosed` không có payload). */
export interface SessionMovedEvent {
  from_table_id: number
  table_id: number
  table_name: string
}

const ITEM_STATUS: Record<string, string> = {
  pending: 'Chờ xác nhận',
  confirmed: 'Đã xác nhận',
  cooking: 'Đang làm',
  ready: 'Sẵn sàng',
  served: 'Đã phục vụ',
  cancelled: 'Đã hủy',
}
export const itemStatusLabel = (s: string) => ITEM_STATUS[s] ?? s
