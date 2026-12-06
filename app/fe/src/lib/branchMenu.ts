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
