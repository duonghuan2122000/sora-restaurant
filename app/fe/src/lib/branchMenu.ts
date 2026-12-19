import { web } from '@/lib/api'

/** Ghi đè bán theo chi nhánh theo hợp đồng E-01. */
export interface ItemOverride {
  branch_id: number
  item_id: number
  enabled: boolean
}

export const fetchItemOverrides = (branchId: number) =>
  web<ItemOverride[]>(`/branches/${branchId}/item-overrides`)

export const setItemEnabled = (branchId: number, itemId: number, enabled: boolean) =>
  web<ItemOverride>(`/branches/${branchId}/item-overrides/${itemId}`, {
    method: 'PUT',
    body: JSON.stringify({ enabled }),
  })

/** Món chưa có ghi đè thì mặc định đang bán tại chi nhánh. */
export const enabledMap = (list: ItemOverride[]): Record<number, boolean> =>
  Object.fromEntries(list.map((o) => [o.item_id, o.enabled]))

/** Giá riêng theo chi nhánh theo hợp đồng E-03 (`price` null = dùng giá chung). */
export interface ItemPrice {
  branch_id: number
  item_id: number
  price: number | null
  base_price: number
}

export const fetchItemPrices = (branchId: number) =>
  web<ItemPrice[]>(`/branches/${branchId}/item-prices`)

export const setItemPrice = (branchId: number, itemId: number, price: number) =>
  web<ItemPrice>(`/branches/${branchId}/item-prices/${itemId}`, {
    method: 'PUT',
    body: JSON.stringify({ price }),
  })

export const resetItemPrice = (branchId: number, itemId: number) =>
  web<ItemPrice>(`/branches/${branchId}/item-prices/${itemId}`, { method: 'DELETE' })

export const priceMap = (list: ItemPrice[]): Record<number, number> =>
  Object.fromEntries(list.filter((p) => p.price !== null).map((p) => [p.item_id, p.price as number]))

/** Khung giờ bán riêng theo chi nhánh theo hợp đồng E-09 (`time_from/time_to` null = dùng khung giờ món chung). */
export interface ItemHours {
  branch_id: number
  item_id: number
  time_from: string | null
  time_to: string | null
  base_time_from: string | null
  base_time_to: string | null
}

export interface TimeWindow {
  from: string
  to: string
}

export const fetchItemHours = (branchId: number) =>
  web<ItemHours[]>(`/branches/${branchId}/item-hours`)

export const setItemHours = (branchId: number, itemId: number, time_from: string, time_to: string) =>
  web<ItemHours>(`/branches/${branchId}/item-hours/${itemId}`, {
    method: 'PUT',
    body: JSON.stringify({ time_from, time_to }),
  })

export const resetItemHours = (branchId: number, itemId: number) =>
  web<ItemHours>(`/branches/${branchId}/item-hours/${itemId}`, { method: 'DELETE' })

export const hourMap = (list: ItemHours[]): Record<number, TimeWindow> =>
  Object.fromEntries(
    list
      .filter((h) => h.time_from && h.time_to)
      .map((h) => [h.item_id, { from: h.time_from as string, to: h.time_to as string }]),
  )

const TIME_RE = /^([01]\d|2[0-3]):[0-5]\d$/

/** Kiểm khung giờ riêng phía client (cùng luật với món chung); trả thông báo lỗi hoặc null. */
export function validateItemHours(from: string, to: string): string | null {
  if (!TIME_RE.test(from) || !TIME_RE.test(to)) return 'Giờ phải có dạng HH:MM (00:00–23:59).'
  if (from === to) return 'Giờ kết thúc phải khác giờ bắt đầu.'
  return null
}
