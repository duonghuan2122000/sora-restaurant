import type { LineSelection } from '@/lib/cartLine'
import type { MenuItem } from '@/lib/customerMenu'

export const NOTE_MAX = 200
export const QTY_MAX = 99

const optionsOf = (item: MenuItem) => (item.option_groups ?? []).flatMap((g) => g.options)

/** Giá một phần: giá món + giá cộng thêm của tùy chọn đã chọn. VNĐ nguyên; server tính lại khi gửi. */
export const unitPrice = (item: MenuItem, optionIds: number[]): number =>
  optionsOf(item)
    .filter((o) => optionIds.includes(o.id))
    .reduce((s, o) => s + o.price_delta, item.price)

/** Trả về thông báo lỗi tiếng Việt (rỗng = hợp lệ). */
export function validateSelection(item: MenuItem, sel: LineSelection): string[] {
  const errs: string[] = []
  const usable = optionsOf(item).filter((o) => !o.sold_out)
  if (sel.toppingIds.some((id) => !usable.some((o) => o.id === id)))
    errs.push('Có tùy chọn vừa hết, vui lòng chọn lại.')
  for (const g of item.option_groups ?? []) {
    const n = g.options.filter((o) => sel.toppingIds.includes(o.id)).length
    if (n < g.min_select) errs.push(`${g.name}: chọn ít nhất ${g.min_select}.`)
    if (n > g.max_select) errs.push(`${g.name}: chọn tối đa ${g.max_select}.`)
  }
  if (sel.note.length > NOTE_MAX) errs.push(`Ghi chú tối đa ${NOTE_MAX} ký tự.`)
  return errs
}

/** Lý do dòng giỏ không gọi được theo menu hiện tại (BR-01, BR-08); `null` = gọi được. */
export function lineProblem(item: MenuItem | undefined, sel: LineSelection): string | null {
  if (!item) return 'Món không còn trong menu'
  if (item.sold_out) return 'Món vừa hết'
  if (item.available_now === false) return `Chỉ bán từ ${item.window?.[0]} đến ${item.window?.[1]}`
  return validateSelection(item, sel).length ? 'Tùy chọn không còn hợp lệ, vui lòng bỏ món' : null
}
