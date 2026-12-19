import { web } from '@/lib/api'

export type MenuItemStatus = 'on_sale' | 'sold_out' | 'hidden'
export type MenuItemStation = 'kitchen' | 'bar' | 'counter'

/** Món của menu chung theo hợp đồng C-05 (`GET /menu/items`). */
export interface MenuItem {
  id: number
  category_id: number
  name: string
  price: number
  compare_price: number | null
  description: string | null
  /** Đường dẫn ảnh món (C-08), `null` = không có ảnh. */
  image_url: string | null
  labels: string[]
  station: MenuItemStation
  status: MenuItemStatus
  time_from: string | null
  time_to: string | null
  sort: number
}

/** Bộ lọc danh sách; trường trống không được gửi lên máy chủ. */
export interface MenuItemFilter {
  category_id?: number | null
  status?: MenuItemStatus | null
  q?: string
}

const STATUS_LABELS: Record<MenuItemStatus, string> = {
  on_sale: 'Đang bán',
  sold_out: 'Tạm hết',
  hidden: 'Ẩn',
}

const STATION_LABELS: Record<MenuItemStation, string> = {
  kitchen: 'Bếp',
  bar: 'Bar',
  counter: 'Quầy',
}

export const MENU_ITEM_STATUSES = Object.keys(STATUS_LABELS) as MenuItemStatus[]

export const formatItemStatus = (s: MenuItemStatus): string => STATUS_LABELS[s]

export const formatStation = (s: MenuItemStation): string => STATION_LABELS[s]

/** Ghép query string, bỏ qua bộ lọc trống; `q` được cắt khoảng trắng. */
export function buildMenuItemQuery(filter: MenuItemFilter): string {
  const params = new URLSearchParams()
  if (filter.category_id != null) params.set('category_id', String(filter.category_id))
  if (filter.status) params.set('status', filter.status)
  const q = filter.q?.trim()
  if (q) params.set('q', q)
  const s = params.toString()
  return s ? `?${s}` : ''
}

export function fetchMenuItems(filter: MenuItemFilter = {}): Promise<MenuItem[]> {
  return web<MenuItem[]>(`/menu/items${buildMenuItemQuery(filter)}`)
}

export type MenuItemLabel = 'new' | 'best' | 'spicy' | 'veg' | 'special'

const LABEL_NAMES: Record<MenuItemLabel, string> = {
  new: 'Món mới',
  best: 'Bán chạy',
  spicy: 'Cay',
  veg: 'Chay',
  special: 'Đặc biệt',
}

export const MENU_ITEM_LABELS = Object.keys(LABEL_NAMES) as MenuItemLabel[]
export const MENU_ITEM_STATIONS = Object.keys(STATION_LABELS) as MenuItemStation[]
export const formatLabel = (l: MenuItemLabel): string => LABEL_NAMES[l]

/** Dữ liệu form món; số để dạng chuỗi để giữ nguyên ô trống. */
export interface MenuItemInput {
  category_id: number | null
  name: string
  price: string
  compare_price: string
  description: string
  image_url: string
  labels: MenuItemLabel[]
  station: MenuItemStation
  status: MenuItemStatus
  time_from: string
  time_to: string
}

export const emptyMenuItemInput = (): MenuItemInput => ({
  category_id: null,
  name: '',
  price: '',
  compare_price: '',
  description: '',
  image_url: '',
  labels: [],
  station: 'kitchen',
  status: 'on_sale',
  time_from: '',
  time_to: '',
})

const hhmm = (t: string | null): string => (t ? t.slice(0, 5) : '')

export const menuItemToInput = (i: MenuItem): MenuItemInput => ({
  category_id: i.category_id,
  name: i.name,
  price: String(i.price),
  compare_price: i.compare_price === null ? '' : String(i.compare_price),
  description: i.description ?? '',
  image_url: i.image_url ?? '',
  labels: i.labels as MenuItemLabel[],
  station: i.station,
  status: i.status,
  time_from: hhmm(i.time_from),
  time_to: hhmm(i.time_to),
})

const TIME_RE = /^([01]\d|2[0-3]):[0-5]\d$/
const INT_RE = /^\d+$/

/** Kiểm tra nhanh phía client theo bảng 4.2 (BE vẫn là nguồn quyết định, làm tròn giá ở BE). */
export function validateMenuItem(input: MenuItemInput): Record<string, string[]> {
  const e: Record<string, string[]> = {}
  const name = input.name.trim()
  if (!name) e.name = ['Vui lòng nhập tên món.']
  else if (name.length > 80) e.name = ['Tên món tối đa 80 ký tự.']
  if (input.category_id === null) e.category_id = ['Vui lòng chọn danh mục.']
  const price = input.price.trim()
  if (!INT_RE.test(price)) e.price = ['Giá phải là số nguyên từ 0 trở lên.']
  const compare = input.compare_price.trim()
  if (compare) {
    if (!INT_RE.test(compare)) e.compare_price = ['Giá gốc phải là số nguyên.']
    else if (!e.price && Number(compare) <= Number(price))
      e.compare_price = ['Giá gốc phải lớn hơn giá bán.']
  }
  if (input.description.trim().length > 300) e.description = ['Mô tả tối đa 300 ký tự.']
  const image = input.image_url.trim()
  if (image.length > 500) e.image_url = ['Đường dẫn ảnh tối đa 500 ký tự.']
  else if (image && !/^https?:\/\//.test(image)) e.image_url = ['Đường dẫn ảnh phải là URL http:// hoặc https://.']
  const from = input.time_from.trim()
  const to = input.time_to.trim()
  if (from && !TIME_RE.test(from)) e.time_from = ['Giờ phải có dạng HH:MM (00:00–23:59).']
  if (to && !TIME_RE.test(to)) e.time_to = ['Giờ phải có dạng HH:MM (00:00–23:59).']
  if (from && !to && !e.time_to) e.time_to = ['Nhập cả giờ kết thúc hoặc để trống cả hai ô.']
  if (to && !from && !e.time_from) e.time_from = ['Nhập cả giờ bắt đầu hoặc để trống cả hai ô.']
  return e
}

/** Nội dung gửi máy chủ: giá là số nguyên JSON, ô tùy chọn trống gửi `null`.
 * `branchIds` (C-16): chỉ gửi khi giới hạn một số chi nhánh; bỏ trống/`null` = tất cả chi nhánh. */
export function buildMenuItemPayload(input: MenuItemInput, branchIds?: number[] | null): Record<string, unknown> {
  const payload: Record<string, unknown> = {
    category_id: input.category_id,
    name: input.name.trim(),
    price: Number(input.price.trim()),
    compare_price: input.compare_price.trim() ? Number(input.compare_price.trim()) : null,
    description: input.description.trim() || null,
    image_url: input.image_url.trim() || null,
    labels: input.labels,
    station: input.station,
    status: input.status,
    time_from: input.time_from.trim() || null,
    time_to: input.time_to.trim() || null,
  }
  if (branchIds && branchIds.length > 0) payload.branch_ids = branchIds
  return payload
}

export function createMenuItem(input: MenuItemInput, branchIds?: number[] | null): Promise<MenuItem> {
  return web<MenuItem>('/menu/items', {
    method: 'POST',
    body: JSON.stringify(buildMenuItemPayload(input, branchIds)),
  })
}

export function updateMenuItem(id: number, input: MenuItemInput): Promise<MenuItem> {
  return web<MenuItem>(`/menu/items/${id}`, { method: 'PUT', body: JSON.stringify(buildMenuItemPayload(input)) })
}

/** Nhân bản món (C-15): sao thuộc tính + nhóm tùy chọn gắn vào, tên thêm hậu tố "(bản sao)". */
export function duplicateMenuItem(id: number): Promise<MenuItem> {
  return web<MenuItem>(`/menu/items/${id}/duplicate`, { method: 'POST' })
}

/** Chi nhánh đang giữ giá riêng của một món (BR-13, Q-03). */
export interface BranchPrice {
  branch_id: number
  branch_name: string
  price: number
}

export function fetchPriceOverrides(id: number): Promise<BranchPrice[]> {
  return web<BranchPrice[]>(`/menu/items/${id}/price-overrides`)
}

/** Đổi giá chung; `override` = true thì đè lên cả giá riêng của chi nhánh. */
export function updateBasePrice(id: number, price: number, override: boolean): Promise<unknown> {
  return web(`/menu/items/${id}/base-price`, {
    method: 'PUT',
    body: JSON.stringify({ price, override_branches: override }),
  })
}

/** Sắp lại toàn bộ thứ tự món trong một danh mục (C-13). */
export function reorderMenuItems(categoryId: number, ids: number[]): Promise<MenuItem[]> {
  return web<MenuItem[]>('/menu/items/reorder', {
    method: 'POST',
    body: JSON.stringify({ category_id: categoryId, ids }),
  })
}
