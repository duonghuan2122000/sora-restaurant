import type { Ref } from 'vue'

/** Dời phần tử từ `from` sang `to`, trả mảng mới (không đổi mảng gốc). */
export function moveAt<T>(list: readonly T[], from: number, to: number): T[] {
  if (from === to || from < 0 || to < 0 || from >= list.length || to >= list.length) return [...list]
  const next = [...list]
  next.splice(to, 0, next.splice(from, 1)[0]!)
  return next
}

/**
 * Kéo thả bằng Pointer Events (chuột + cảm ứng; tay cầm cần `touch-action: none`).
 * Mỗi hàng gắn `data-sort-id`; thả xong gọi `commit(rows mới)`, lỗi thì `commit` tự hoàn tác.
 * shortcut: chưa tự cuộn trang khi kéo sát mép, bổ sung nếu danh sách dài.
 */
export function useDragSort<T extends { id: number }>(
  rows: Ref<T[]>,
  commit: (next: T[], previous: T[]) => void | Promise<void>,
) {
  let start: T[] | null = null

  function onDown(e: PointerEvent, id: number) {
    start = rows.value
    ;(e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId)
    dragId = id
  }
  let dragId: number | null = null

  function onMove(e: PointerEvent) {
    if (dragId === null) return
    const el = document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>('[data-sort-id]')
    if (!el) return
    const from = rows.value.findIndex((r) => r.id === dragId)
    const to = rows.value.findIndex((r) => String(r.id) === el.dataset.sortId)
    if (to >= 0 && to !== from) rows.value = moveAt(rows.value, from, to)
  }

  function onUp() {
    if (dragId === null || !start) return
    const previous = start
    dragId = null
    start = null
    if (previous.some((r, i) => r.id !== rows.value[i]?.id)) void commit(rows.value, previous)
  }

  /** Bàn phím: mũi tên lên/xuống trên tay cầm. */
  function onKey(e: KeyboardEvent, id: number) {
    const delta = e.key === 'ArrowUp' ? -1 : e.key === 'ArrowDown' ? 1 : 0
    if (!delta) return
    e.preventDefault()
    const from = rows.value.findIndex((r) => r.id === id)
    const to = from + delta
    if (to < 0 || to >= rows.value.length) return
    const previous = rows.value
    rows.value = moveAt(previous, from, to)
    void commit(rows.value, previous)
  }

  return { onDown, onMove, onUp, onKey }
}
