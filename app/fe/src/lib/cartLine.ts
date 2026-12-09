/** Giá dòng giỏ và khóa gộp dòng (F-10). Chỉ để hiển thị; server luôn tính lại giá khi gửi đơn. */
export interface LineSelection {
  itemId: number
  variantId: number | null
  toppingIds: number[]
  note: string
}

/** Giá một phần = giá biến thể (hoặc giá món nếu không có biến thể) + tổng giá topping. VNĐ nguyên. */
export const lineUnitPrice = (basePrice: number, toppingPrices: number[]): number =>
  toppingPrices.reduce((sum, p) => sum + p, basePrice)

export const lineTotal = (basePrice: number, toppingPrices: number[], qty: number): number =>
  lineUnitPrice(basePrice, toppingPrices) * qty

/** Cùng món + biến thể + topping (không phụ thuộc thứ tự) + ghi chú (đã trim) → cùng khóa → gộp dòng. */
export const lineKey = (s: LineSelection): string =>
  JSON.stringify([s.itemId, s.variantId, [...s.toppingIds].sort((a, b) => a - b), s.note.trim()])
