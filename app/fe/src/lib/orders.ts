import { api } from '@/lib/api'
import type { CartLine } from '@/stores/cart'

export interface CreatedOrder {
  id: number
  status: string
  replayed: boolean
}

/** Gửi lượt gọi (H-03). Cùng `key` gửi lại (mạng chập chờn) chỉ tạo 1 lượt (BR-03). */
export function submitOrder(token: string, key: string, lines: CartLine[]): Promise<CreatedOrder> {
  return api<CreatedOrder>(`/customer/sessions/${encodeURIComponent(token)}/orders`, {
    method: 'POST',
    body: JSON.stringify({
      idempotency_key: key,
      lines: lines.map((l) => ({
        item_id: l.itemId,
        qty: l.qty,
        option_ids: l.toppingIds,
        note: l.note || undefined,
      })),
    }),
  })
}
