import { web } from '@/lib/api'

/** Trạng thái Tạm hết theo chi nhánh, hợp đồng E-05 (GET chỉ trả các món đang Tạm hết). */
export interface SoldOut {
  branch_id: number
  item_id: number
  sold_out: boolean
}

export const fetchSoldOut = (branchId: number) => web<SoldOut[]>(`/branches/${branchId}/sold-out`)

export const setSoldOut = (branchId: number, itemId: number, soldOut: boolean) =>
  web<SoldOut>(`/branches/${branchId}/sold-out/${itemId}`, {
    method: 'PUT',
    body: JSON.stringify({ sold_out: soldOut }),
  })

export const soldOutSet = (list: SoldOut[]): Set<number> =>
  new Set(list.filter((s) => s.sold_out).map((s) => s.item_id))
