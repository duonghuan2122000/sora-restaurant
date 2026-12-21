import { web } from '@/lib/api'

/** Tổng hợp theo hợp đồng R-01. */
export interface RevenueTotals {
  sessions: number
  items: number
  revenue: number
  avg_per_session: number
}

export interface RevenueDay extends RevenueTotals {
  date: string
}

export type RevenueGroup = 'day' | 'week' | 'month'

export interface RevenueReport {
  branch_id: number
  group: RevenueGroup
  from: string
  to: string
  days: RevenueDay[]
  totals: RevenueTotals
}

/** Khớp giới hạn của R-01. */
export const MAX_RANGE_DAYS = 92

const DAY_MS = 86_400_000
const ymd = (ms: number) => new Date(ms).toISOString().slice(0, 10)

/** 7 ngày gần nhất tính cả hôm nay, theo giờ Việt Nam (UTC+7) bất kể múi giờ trình duyệt. */
export function defaultRange(now: Date = new Date()): { from: string; to: string } {
  const today = now.getTime() + 7 * 3_600_000
  return { from: ymd(today - 6 * DAY_MS), to: ymd(today) }
}

/** Kiểm tra cục bộ trước khi gọi. Trả thông báo lỗi hoặc chuỗi rỗng nếu hợp lệ. */
export function validateRange(from: string, to: string): string {
  const re = /^\d{4}-\d{2}-\d{2}$/
  if (!re.test(from) || !re.test(to)) return 'Vui lòng chọn đủ ngày bắt đầu và kết thúc.'
  const span = (Date.parse(to) - Date.parse(from)) / DAY_MS
  if (span < 0) return 'Ngày bắt đầu phải trước ngày kết thúc.'
  if (span + 1 > MAX_RANGE_DAYS) return `Chỉ xem tối đa ${MAX_RANGE_DAYS} ngày một lần.`
  return ''
}

export function fetchRevenue(
  branchId: number,
  from: string,
  to: string,
  group: RevenueGroup = 'day',
): Promise<RevenueReport> {
  return web<RevenueReport>(
    `/branches/${branchId}/reports/revenue?from=${from}&to=${to}&group=${group}`,
  )
}

/** Hợp đồng R-09: doanh thu từng chi nhánh + tổng toàn chuỗi (chỉ Owner). */
export interface ChainRevenue {
  from: string
  to: string
  branches: (RevenueTotals & { branch_id: number; code: string; name: string })[]
  totals: RevenueTotals
}

export function fetchChainRevenue(from: string, to: string): Promise<ChainRevenue> {
  return web<ChainRevenue>(`/reports/revenue/chain?from=${from}&to=${to}`)
}
