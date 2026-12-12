import { web } from '@/lib/api'
import type { OptionGroup } from '@/lib/optionGroups'

/** Trạng thái Tạm hết của tùy chọn theo chi nhánh, hợp đồng E-07 (GET chỉ trả tùy chọn đang hết). */
export interface OptionSoldOut {
  branch_id: number
  option_id: number
  sold_out: boolean
}

export const fetchOptionSoldOut = (branchId: number) =>
  web<OptionSoldOut[]>(`/branches/${branchId}/option-sold-out`)

export const setOptionBranchSoldOut = (branchId: number, optionId: number, soldOut: boolean) =>
  web<OptionSoldOut>(`/branches/${branchId}/option-sold-out/${optionId}`, {
    method: 'PUT',
    body: JSON.stringify({ sold_out: soldOut }),
  })

/** Danh sách nhóm tùy chọn để bật/tắt hết; khác `/menu/option-groups` (chỉ Owner), staff và bếp cũng gọi được. */
export const fetchBranchOptionGroups = (branchId: number) =>
  web<OptionGroup[]>(`/branches/${branchId}/option-groups`)
