import { web, type FieldErrors } from '@/lib/api'

export type BulkMode = 'percent' | 'amount'
export type BulkScope = 'all' | 'category' | 'items'

export interface BulkInput {
  mode: BulkMode
  /** Chuỗi người dùng nhập (cho phép dấu âm để giảm). */
  value: string
  scope: BulkScope
  category_id: number | null
  item_ids: number[]
}

export interface BulkChange {
  item_id: number
  name: string
  old_price: number
  new_price: number
  kept_branches: number
}

export interface BulkSkip {
  item_id: number
  name: string
  reason: string
}

/** Kết quả `POST /menu/items/bulk-price` (Q-05). */
export interface BulkResult {
  applied: boolean
  changes: BulkChange[]
  skipped: BulkSkip[]
}

export const emptyBulkInput = (): BulkInput => ({
  mode: 'percent',
  value: '',
  scope: 'all',
  category_id: null,
  item_ids: [],
})

/** Kiểm tra phía client, cùng luật với máy chủ; trả lỗi theo trường (rỗng = hợp lệ). */
export function validateBulk(input: BulkInput): FieldErrors {
  const errors: FieldErrors = {}
  const v = input.value.trim()
  if (v === '' || !Number.isFinite(Number(v))) errors.value = ['Vui lòng nhập một số.']
  else if (Number(v) === 0) errors.value = ['Giá trị phải khác 0.']
  else if (input.mode === 'amount' && !Number.isInteger(Number(v))) {
    errors.value = ['Số tiền phải là số nguyên.']
  }
  if (input.scope === 'category' && input.category_id == null) {
    errors.scope = ['Vui lòng chọn danh mục.']
  }
  if (input.scope === 'items' && input.item_ids.length === 0) {
    errors.scope = ['Vui lòng chọn ít nhất một món.']
  }
  return errors
}

export function buildBulkPayload(input: BulkInput, apply: boolean): Record<string, unknown> {
  const body: Record<string, unknown> = {
    mode: input.mode,
    value: Number(input.value.trim()),
    scope: input.scope,
    apply,
  }
  if (input.scope === 'category') body.category_id = input.category_id
  if (input.scope === 'items') body.item_ids = input.item_ids
  return body
}

export function submitBulkPrice(input: BulkInput, apply: boolean): Promise<BulkResult> {
  return web<BulkResult>('/menu/items/bulk-price', {
    method: 'POST',
    body: JSON.stringify(buildBulkPayload(input, apply)),
  })
}
