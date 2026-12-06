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
