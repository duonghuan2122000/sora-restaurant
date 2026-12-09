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
