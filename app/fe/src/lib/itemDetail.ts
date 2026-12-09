import type { LineSelection } from '@/lib/cartLine'
import type { MenuItem } from '@/lib/customerMenu'

export const NOTE_MAX = 200
export const QTY_MAX = 99

/** Khoảng số topping được chọn: mặc định 0..tổng số topping. */
export const toppingRange = (item: MenuItem): [number, number] => {
  const n = item.toppings?.length ?? 0
  return [item.topping_min ?? 0, Math.min(item.topping_max ?? n, n)]
}

/** Giá một phần: giá biến thể (hoặc giá món) + giá cộng thêm của topping đã chọn. */
export function unitPrice(item: MenuItem, variantId: number | null, toppingIds: number[]): number {
  const base = item.variants?.find((v) => v.id === variantId)?.price ?? item.price
  const extra = (item.toppings ?? [])
    .filter((t) => toppingIds.includes(t.id))
    .reduce((s, t) => s + t.price_delta, 0)
  return base + extra
}

/** Trả về thông báo lỗi tiếng Việt (rỗng = hợp lệ). */
export function validateSelection(item: MenuItem, sel: LineSelection): string[] {
  const errs: string[] = []
  if (item.variants?.length && !item.variants.some((v) => v.id === sel.variantId))
    errs.push('Vui lòng chọn một biến thể.')
  const [min, max] = toppingRange(item)
  const n = sel.toppingIds.length
  if (n < min) errs.push(`Chọn ít nhất ${min} topping.`)
  if (n > max) errs.push(`Chọn tối đa ${max} topping.`)
  if (sel.note.length > NOTE_MAX) errs.push(`Ghi chú tối đa ${NOTE_MAX} ký tự.`)
  return errs
}
