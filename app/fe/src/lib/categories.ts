import { web } from '@/lib/api'

/** Danh mục theo hợp đồng C-01. */
export interface Category {
  id: number
  name: string
  sort: number
  visible: boolean
  time_from: string | null
  time_to: string | null
}

/** Dữ liệu form tạo/sửa danh mục. */
export interface CategoryInput {
  name: string
  visible: boolean
  time_from: string
  time_to: string
}

export const emptyCategoryInput = (): CategoryInput => ({
  name: '',
  visible: true,
  time_from: '',
  time_to: '',
})

/** Cắt giờ về `HH:MM` (phòng khi máy chủ trả `HH:MM:SS`). */
const hhmm = (t: string | null): string => (t ? t.slice(0, 5) : '')

export const categoryToInput = (c: Category): CategoryInput => ({
  name: c.name,
  visible: c.visible,
  time_from: hhmm(c.time_from),
  time_to: hhmm(c.time_to),
})

const TIME_RE = /^([01]\d|2[0-3]):[0-5]\d$/

/** Kiểm tra nhanh phía client (tên trường khớp lỗi máy chủ). Rỗng = hợp lệ. */
export function validateCategory(input: CategoryInput): Record<string, string[]> {
  const errors: Record<string, string[]> = {}
  const name = input.name.trim()
  if (!name) errors.name = ['Vui lòng nhập tên danh mục.']
  else if (name.length > 60) errors.name = ['Tên danh mục tối đa 60 ký tự.']
  const from = input.time_from.trim()
  const to = input.time_to.trim()
  if (from && !TIME_RE.test(from)) errors.time_from = ['Giờ phải có dạng HH:MM (00:00–23:59).']
  if (to && !TIME_RE.test(to)) errors.time_to = ['Giờ phải có dạng HH:MM (00:00–23:59).']
  if (from && !to && !errors.time_to) errors.time_to = ['Nhập cả giờ kết thúc hoặc để trống cả hai ô.']
  if (to && !from && !errors.time_from) errors.time_from = ['Nhập cả giờ bắt đầu hoặc để trống cả hai ô.']
  return errors
}

/** Nội dung gửi máy chủ; ô giờ trống gửi `null` (nghĩa là xóa khung giờ). */
export function buildCategoryPayload(input: CategoryInput): Record<string, unknown> {
  return {
    name: input.name.trim(),
    visible: input.visible,
    time_from: input.time_from.trim() || null,
    time_to: input.time_to.trim() || null,
  }
}

/** Mô tả khung giờ để hiển thị; `null` nếu danh mục hiển thị cả ngày. */
export function formatTimeRange(c: Pick<Category, 'time_from' | 'time_to'>): string | null {
  if (!c.time_from || !c.time_to) return null
  const from = hhmm(c.time_from)
  const to = hhmm(c.time_to)
  return from > to ? `${from}–${to} (qua nửa đêm)` : `${from}–${to}`
}

export async function fetchCategories(): Promise<Category[]> {
  const res = await web<Category[] | { data: Category[] }>('/menu/categories')
  return Array.isArray(res) ? res : res.data
}

export function createCategory(input: CategoryInput): Promise<Category> {
  return web<Category>('/menu/categories', {
    method: 'POST',
    body: JSON.stringify(buildCategoryPayload(input)),
  })
}

export function updateCategory(id: number, input: CategoryInput): Promise<Category> {
  return web<Category>(`/menu/categories/${id}`, {
    method: 'PUT',
    body: JSON.stringify(buildCategoryPayload(input)),
  })
}

/** Ẩn/hiện nhanh: chỉ gửi trường `visible`. */
export function setCategoryVisible(id: number, visible: boolean): Promise<Category> {
  return web<Category>(`/menu/categories/${id}`, {
    method: 'PUT',
    body: JSON.stringify({ visible }),
  })
}

export function deleteCategory(id: number): Promise<void> {
  return web<void>(`/menu/categories/${id}`, { method: 'DELETE' })
}

/** Sắp lại toàn bộ thứ tự danh mục (C-13). */
export function reorderCategories(ids: number[]): Promise<Category[]> {
  return web<Category[]>('/menu/categories/reorder', {
    method: 'POST',
    body: JSON.stringify({ ids }),
  })
}
