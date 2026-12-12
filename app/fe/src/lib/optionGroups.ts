import { web } from '@/lib/api'

/** Lựa chọn theo hợp đồng C-09. */
export interface Option {
  id: number
  name: string
  price_delta: number
  sold_out: boolean
  sort: number
}

/** Nhóm tùy chọn kèm lựa chọn chưa xóa. */
export interface OptionGroup {
  id: number
  name: string
  min_select: number
  max_select: number
  options: Option[]
}

export interface GroupInput {
  name: string
  min_select: number | string
  max_select: number | string
}

export interface OptionInput {
  name: string
  price_delta: number | string
}

type Errors = Record<string, string[]>

const isInt = (v: number | string) => String(v).trim() !== '' && Number.isInteger(Number(v))

function checkName(name: string, label: string, errors: Errors) {
  const n = name.trim()
  if (!n) errors.name = [`Vui lòng nhập tên ${label}.`]
  else if (n.length > 60) errors.name = [`Tên ${label} tối đa 60 ký tự.`]
}

export function validateGroup(input: GroupInput): Errors {
  const errors: Errors = {}
  checkName(input.name, 'nhóm', errors)
  const okMin = isInt(input.min_select) && Number(input.min_select) >= 0
  const okMax = isInt(input.max_select) && Number(input.max_select) >= 0
  if (!okMin) errors.min_select = ['Số chọn tối thiểu phải là số nguyên ≥ 0.']
  if (!okMax) errors.max_select = ['Số chọn tối đa phải là số nguyên ≥ 0.']
  if (okMin && okMax && Number(input.min_select) > Number(input.max_select))
    errors.min_select = ['Số chọn tối thiểu không được lớn hơn tối đa.']
  return errors
}

export function validateOption(input: OptionInput): Errors {
  const errors: Errors = {}
  checkName(input.name, 'lựa chọn', errors)
  if (!isInt(input.price_delta) || Number(input.price_delta) < 0)
    errors.price_delta = ['Giá cộng thêm phải là số nguyên VNĐ ≥ 0.']
  return errors
}

export const groupPayload = (i: GroupInput) => ({
  name: i.name.trim(),
  min_select: Number(i.min_select),
  max_select: Number(i.max_select),
})

export const optionPayload = (i: OptionInput) => ({
  name: i.name.trim(),
  price_delta: Number(i.price_delta),
})

/** Mô tả quy tắc chọn: "Chọn 1 (bắt buộc)", "Chọn 0–3 (tùy chọn)". */
export function describeSelect(g: Pick<OptionGroup, 'min_select' | 'max_select'>): string {
  const need = g.min_select >= 1 ? 'bắt buộc' : 'tùy chọn'
  const range = g.min_select === g.max_select ? `${g.max_select}` : `${g.min_select}–${g.max_select}`
  return `Chọn ${range} (${need})`
}

const base = '/menu/option-groups'
const send = <T>(url: string, method: string, body?: unknown) =>
  web<T>(url, { method, body: body === undefined ? undefined : JSON.stringify(body) })

export async function fetchOptionGroups(): Promise<OptionGroup[]> {
  const res = await web<OptionGroup[] | { data: OptionGroup[] }>(base)
  return Array.isArray(res) ? res : res.data
}
export const createGroup = (i: GroupInput) => send<OptionGroup>(base, 'POST', groupPayload(i))
export const updateGroup = (id: number, i: GroupInput) =>
  send<OptionGroup>(`${base}/${id}`, 'PUT', groupPayload(i))
export const deleteGroup = (id: number) => send<void>(`${base}/${id}`, 'DELETE')
export const createOption = (g: number, i: OptionInput) =>
  send<Option>(`${base}/${g}/options`, 'POST', optionPayload(i))
export const updateOption = (g: number, id: number, i: OptionInput) =>
  send<Option>(`${base}/${g}/options/${id}`, 'PUT', optionPayload(i))
export const setOptionSoldOut = (g: number, id: number, sold_out: boolean) =>
  send<Option>(`${base}/${g}/options/${id}`, 'PUT', { sold_out })
export const deleteOption = (g: number, id: number) =>
  send<void>(`${base}/${g}/options/${id}`, 'DELETE')
export const reorderOptions = (g: number, ids: number[]) =>
  send<Option[]>(`${base}/${g}/options/reorder`, 'POST', { ids })

const itemBase = (item: number) => `/menu/items/${item}/option-groups`
export const fetchItemGroups = (item: number) => send<OptionGroup[]>(itemBase(item), 'GET')
export const attachGroup = (item: number, group_id: number) =>
  send<OptionGroup[]>(itemBase(item), 'POST', { group_id })
export const detachGroup = (item: number, group: number) =>
  send<void>(`${itemBase(item)}/${group}`, 'DELETE')
export const reorderItemGroups = (item: number, ids: number[]) =>
  send<OptionGroup[]>(`${itemBase(item)}/reorder`, 'POST', { ids })
