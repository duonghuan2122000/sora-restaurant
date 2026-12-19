import type Echo from 'laravel-echo'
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

/** RT-05: sự kiện backend phát trên kênh bếp (tên trần, Echo cần dấu `.` đầu — N-04). */
export const KITCHEN_EVENTS = ['OrderBatchConfirmed', 'OrderItemCancelled'] as const

/** RT-05: nghe kênh riêng tư `branch.{id}.kitchen` của chi nhánh; gọi `onChange` mỗi khi có sự kiện. */
export function subscribeKitchen(
  echo: Echo<'reverb'>,
  branchId: number,
  onChange: () => void,
): () => void {
  const name = `branch.${branchId}.kitchen`
  const channel = echo.private(name)
  for (const event of KITCHEN_EVENTS) channel.listen(`.${event}`, onChange)
  return () => {
    echo.leaveChannel(`private-${name}`)
  }
}

/** K-05: ngưỡng cảnh báo bếp mặc định (B-07) và ngưỡng của chi nhánh cho màn KDS. */
export const KITCHEN_ALERT_DEFAULT = 15

export const fetchKitchenAlertMinutes = (branchId: number) =>
  web<{ kitchen_alert_minutes: number }>(`/branches/${branchId}/kitchen/settings`)

/** K-05: thẻ đã chờ tới/vượt ngưỡng cảnh báo. */
export const isOverdue = (since: string, now: number, threshold: number): boolean =>
  waitMinutes(since, now) >= threshold

/** Hợp đồng K-03: trạng thái sau khi chuyển (`ready`) hoặc hoàn tác (`cooking`). */
export interface MovedResult {
  ids: number[]
  status: 'ready' | 'cooking'
}

const stationQuery = (station?: Station) => (station ? `?station=${station}` : '')

/** K-03: một món Đang làm → Sẵn sàng. */
export const markItemReady = (branchId: number, itemId: number, station?: Station) =>
  web<MovedResult>(`/branches/${branchId}/kitchen/items/${itemId}/ready${stationQuery(station)}`, {
    method: 'POST',
  })

/** K-03: mọi món Đang làm của trạm trong lượt gọi → Sẵn sàng. */
export const markBatchReady = (branchId: number, batchId: number, station?: Station) =>
  web<MovedResult>(`/branches/${branchId}/kitchen/batches/${batchId}/ready${stationQuery(station)}`, {
    method: 'POST',
  })

/** K-03: hoàn tác Sẵn sàng → Đang làm cho danh sách món (1–100). */
export const undoReady = (branchId: number, ids: number[], station?: Station) =>
  web<MovedResult>(`/branches/${branchId}/kitchen/items/undo${stationQuery(station)}`, {
    method: 'POST',
    body: JSON.stringify({ ids }),
  })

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

export interface MergedItem {
  name: string
  options: string[]
  note: string | null
  qty: number
  tables: string[]
}

/** K-06: gộp món cùng tên + tùy chọn + ghi chú (tổng qty, danh sách bàn); khác ghi chú/tùy chọn thì tách dòng. */
export function mergeItems(items: KitchenItem[]): MergedItem[] {
  const out = new Map<string, MergedItem>()
  for (const it of items) {
    const options = optionLabels(it.options)
    const note = it.note?.trim() || null
    const key = JSON.stringify([it.name, options, note])
    const m = out.get(key)
    if (!m) out.set(key, { name: it.name, options, note, qty: it.qty, tables: [it.table_name] })
    else {
      m.qty += it.qty
      if (!m.tables.includes(it.table_name)) m.tables.push(it.table_name)
    }
  }
  return [...out.values()]
}
