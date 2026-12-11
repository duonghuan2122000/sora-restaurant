import { web } from '@/lib/api'

/** Một dòng lịch sử giá (hợp đồng Q-01/Q-02). `branch_id` null = giá chung. */
export interface PriceHistoryEntry {
  id: number
  branch_id: number | null
  branch_name: string | null
  old_price: number
  new_price: number
  changed_by: string
  changed_at: string
}

/** Mới nhất trước; không đổi mảng đầu vào. */
export function sortNewestFirst(rows: PriceHistoryEntry[]): PriceHistoryEntry[] {
  return [...rows].sort((a, b) => Date.parse(b.changed_at) - Date.parse(a.changed_at))
}

export async function fetchPriceHistory(itemId: number): Promise<PriceHistoryEntry[]> {
  const res = await web<{ items: PriceHistoryEntry[] }>(`/menu-items/${itemId}/price-history`)
  return sortNewestFirst(res.items)
}
