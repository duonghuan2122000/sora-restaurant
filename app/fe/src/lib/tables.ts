import { web } from '@/lib/api'

/** Bàn theo hợp đồng D-03. `qr_token` không hiển thị trên màn này. */
export interface Table {
  id: number
  area_id: number
  name: string
  seats: number
  qr_token: string
  active: boolean
}

/** Giới hạn số bàn một lần tạo hàng loạt, khớp `BULK_MAX` của D-04. */
export const BULK_MAX = 50

export interface BulkInput {
  prefix: string
  from: string
  to: string
  areaId: number | null
}

export const emptyBulkInput = (): BulkInput => ({ prefix: 'B', from: '1', to: '10', areaId: null })

/** Sinh tên dãy: `B01`…`B20` (đệm 2 chữ số, số lớn hơn giữ nguyên). Dãy ngược → []. */
export function buildTableNames(prefix: string, from: number, to: number): string[] {
  const p = prefix.trim()
  const names: string[] = []
  for (let n = from; n <= to; n++) names.push(`${p}${String(n).padStart(2, '0')}`)
  return names
}

/** Kiểm tra cục bộ trước khi gửi. Rỗng = hợp lệ. Trùng với bàn có sẵn do server báo. */
export function validateBulkTables(input: BulkInput): Record<string, string[]> {
  const errors: Record<string, string[]> = {}
  const prefix = input.prefix.trim()
  const from = Number(input.from)
  const to = Number(input.to)

  if (!prefix) errors.prefix = ['Vui lòng nhập tiền tố tên bàn.']
  else if (prefix.length > 20) errors.prefix = ['Tiền tố tối đa 20 ký tự.']

  if (!Number.isInteger(from) || from < 1) errors.from = ['Số bắt đầu phải là số nguyên từ 1.']
  if (!Number.isInteger(to) || to < 1) errors.to = ['Số kết thúc phải là số nguyên từ 1.']

  if (!errors.from && !errors.to) {
    if (from > to) errors.to = ['Số kết thúc phải lớn hơn hoặc bằng số bắt đầu.']
    else if (to - from + 1 > BULK_MAX)
      errors.to = [`Mỗi lần tạo tối đa ${BULK_MAX} bàn.`]
  }

  if (input.areaId === null) errors.area_id = ['Vui lòng chọn khu vực.']
  return errors
}

export async function fetchTables(branchId: number): Promise<Table[]> {
  const res = await web<Table[] | { data: Table[] }>(`/branches/${branchId}/tables`)
  return Array.isArray(res) ? res : res.data
}

/** URL trong mã QR của bàn (nghiệp vụ mục 5). */
export const qrUrl = (origin: string, branchCode: string, token: string): string =>
  `${origin}/m/${branchCode}/${token}`

/** D-09: URL trong mã QR chung của chi nhánh — chỉ xem menu. */
export const branchQrUrl = (origin: string, branchCode: string): string =>
  `${origin}/m/b/${branchCode}`

/** D-06: sinh token mới, token cũ hết hiệu lực ngay; trả bàn đã cập nhật. */
export function rotateTableQr(branchId: number, tableId: number): Promise<Table> {
  return web<Table>(`/branches/${branchId}/tables/${tableId}/rotate-qr`, { method: 'POST' })
}

/** D-04: `area_id` + danh sách tên; server trả 201 kèm các bàn vừa tạo. */
export function bulkCreateTables(
  branchId: number,
  areaId: number,
  names: string[],
): Promise<Table[]> {
  return web<Table[]>(`/branches/${branchId}/tables/bulk`, {
    method: 'POST',
    body: JSON.stringify({ area_id: areaId, names }),
  })
}
