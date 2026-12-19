import { web } from '@/lib/api'
import type { CreatedOrder } from '@/lib/orders'
import type { CartLine } from '@/stores/cart'

/** S-15: nhân viên thêm món hộ khách vào phiên đang mở (`source = staff`), cùng hợp đồng body với luồng khách H-03. */
export function submitStaffOrder(
  branchId: number,
  sessionId: number,
  key: string,
  lines: CartLine[],
  seenPrices: Record<string, number> = {},
): Promise<CreatedOrder> {
  return web<CreatedOrder>(`/branches/${branchId}/sessions/${sessionId}/orders`, {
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
