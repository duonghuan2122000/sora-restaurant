import { defineStore } from 'pinia'
import { computed, ref, watch } from 'vue'
import { lineKey, type LineSelection } from '@/lib/cartLine'

export interface CartLine extends LineSelection {
  key: string
  qty: number
}

const KEY = 'sora-cart'
const MAX_QTY = 99
const clamp = (q: number) => Math.min(MAX_QTY, Math.floor(q))

function restore(): CartLine[] {
  try {
    const raw = JSON.parse(localStorage.getItem(KEY) ?? '[]')
    if (!Array.isArray(raw)) return []
    return raw.filter(
      (l) =>
        l && typeof l.key === 'string' && Number.isInteger(l.qty) && l.qty > 0 && Array.isArray(l.toppingIds),
    )
  } catch {
    return []
  }
}

/** Giỏ hàng khách (BR-12): lưu trên máy để tải lại không mất. Không giữ giá — server tính lại khi gửi đơn. */
export const useCartStore = defineStore('cart', () => {
  const lines = ref<CartLine[]>(restore())

  watch(
    lines,
    (v) => {
      try {
        localStorage.setItem(KEY, JSON.stringify(v))
      } catch {
        // Bị chặn lưu trữ: giỏ vẫn dùng được trong bộ nhớ.
      }
    },
    { deep: true },
  )

  const count = computed(() => lines.value.reduce((s, l) => s + l.qty, 0))

  function add(sel: LineSelection, qty = 1) {
    if (qty < 1) return
    const s = { ...sel, note: sel.note.trim(), toppingIds: [...sel.toppingIds] }
    const key = lineKey(s)
    const found = lines.value.find((l) => l.key === key)
    if (found) found.qty = clamp(found.qty + qty)
    else lines.value.push({ ...s, key, qty: clamp(qty) })
  }

  function remove(key: string) {
    lines.value = lines.value.filter((l) => l.key !== key)
  }

  function setQty(key: string, qty: number) {
    if (qty < 1) return remove(key)
    const found = lines.value.find((l) => l.key === key)
    if (found) found.qty = clamp(qty)
  }

  /** Đổi ghi chú đổi khóa dòng; trùng dòng khác thì gộp số lượng. */
  function setNote(key: string, note: string) {
    const found = lines.value.find((l) => l.key === key)
    if (!found) return
    const next = { ...found, note: note.trim().slice(0, 200) }
    const newKey = lineKey(next)
    const other = lines.value.find((l) => l.key === newKey && l !== found)
    if (other) {
      other.qty = clamp(other.qty + found.qty)
      lines.value = lines.value.filter((l) => l !== found)
    } else {
      found.note = next.note
      found.key = newKey
    }
  }

  function clear() {
    lines.value = []
  }

  return { lines, count, add, setQty, setNote, remove, clear }
})
