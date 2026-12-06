import { web } from '@/lib/api'

/** Khu vực theo hợp đồng D-01. */
export interface Area {
  id: number
  name: string
  sort: number
}

/** Dữ liệu form tạo/sửa khu vực. */
export interface AreaInput {
  name: string
}

export const emptyAreaInput = (): AreaInput => ({ name: '' })

export const areaToInput = (a: Area): AreaInput => ({ name: a.name })

/** Kiểm tra nhanh phía client (tên trường khớp lỗi máy chủ). Rỗng = hợp lệ. */
export function validateArea(input: AreaInput): Record<string, string[]> {
  const errors: Record<string, string[]> = {}
  const name = input.name.trim()
  if (!name) errors.name = ['Vui lòng nhập tên khu vực.']
  else if (name.length > 60) errors.name = ['Tên khu vực tối đa 60 ký tự.']
  return errors
}

export function buildAreaPayload(input: AreaInput): Record<string, unknown> {
  return { name: input.name.trim() }
}

export async function fetchAreas(branchId: number): Promise<Area[]> {
  const res = await web<Area[] | { data: Area[] }>(`/branches/${branchId}/areas`)
  return Array.isArray(res) ? res : res.data
}

export function createArea(branchId: number, input: AreaInput): Promise<Area> {
  return web<Area>(`/branches/${branchId}/areas`, {
    method: 'POST',
    body: JSON.stringify(buildAreaPayload(input)),
  })
}

export function updateArea(branchId: number, id: number, input: AreaInput): Promise<Area> {
  return web<Area>(`/branches/${branchId}/areas/${id}`, {
    method: 'PUT',
    body: JSON.stringify(buildAreaPayload(input)),
  })
}

/** Sắp lại toàn bộ thứ tự khu vực của chi nhánh trong một thao tác. */
export function reorderAreas(branchId: number, ids: number[]): Promise<Area[]> {
  return web<Area[]>(`/branches/${branchId}/areas/reorder`, {
    method: 'POST',
    body: JSON.stringify({ ids }),
  })
}

export function deleteArea(branchId: number, id: number): Promise<void> {
  return web<void>(`/branches/${branchId}/areas/${id}`, { method: 'DELETE' })
}
