import { web } from '@/lib/api'

/** Hợp đồng K-01: GET /branches/{b}/kitchen/items[?station=] → mảng phẳng món `cooking`, cũ nhất lên đầu. */
export type Station = 'kitchen' | 'bar' | 'counter'

export const STATION_LABELS: Record<Station, string> = {
  kitchen: 'Bếp',
  bar: 'Quầy bar',
  counter: 'Quầy',
}

export interface KitchenItem {
  id: number
  batch_id: number
  session_id: number
  table_name: string
  name: string
  qty: number
  note: string | null
  options: unknown
  batch_note: string | null
  cooking_at: string
}

export interface KdsCard {
  batch_id: number
  table_name: string
  batch_note: string | null
  /** Giờ gọi = cooking_at sớm nhất của thẻ. */
  since: string
  items: KitchenItem[]
}

export const fetchKitchenItems = (branchId: number, station?: Station) =>
  web<KitchenItem[]>(`/branches/${branchId}/kitchen/items${station ? `?station=${station}` : ''}`)

/** Gom món theo lượt gọi; thứ tự thẻ theo món đầu tiên (đã cũ nhất lên đầu). */
export function groupByBatch(items: KitchenItem[]): KdsCard[] {
  const cards = new Map<number, KdsCard>()
  for (const it of items) {
    const card = cards.get(it.batch_id)
    if (card) card.items.push(it)
    else
      cards.set(it.batch_id, {
        batch_id: it.batch_id,
        table_name: it.table_name,
        batch_note: it.batch_note,
        since: it.cooking_at,
        items: [it],
      })
  }
  return [...cards.values()]
}

/** Số phút đã chờ (làm tròn xuống, không âm). */
export const waitMinutes = (since: string, now: number): number =>
  Math.max(0, Math.floor((now - new Date(since).getTime()) / 60000))

/** `options` do BE trả dạng tự do: nhận mảng chuỗi hoặc mảng đối tượng có `name`. */
export function optionLabels(options: unknown): string[] {
  if (!Array.isArray(options)) return []
  return options
    .map((o) => (typeof o === 'string' ? o : ((o as { name?: unknown } | null)?.name ?? '')))
    .map(String)
    .filter(Boolean)
}
