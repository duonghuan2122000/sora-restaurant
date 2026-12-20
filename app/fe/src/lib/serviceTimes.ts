import { web } from '@/lib/api'

/** Một chặng phục vụ (R-07): `seconds` là null khi không có dòng món nào đủ hai mốc. */
export interface Stage {
  seconds: number | null
  lines: number
}

export interface ServiceTimeReport {
  branch_name: string
  lines: number
  confirm: Stage
  prepare: Stage
  serve: Stage
  total: Stage
}

export function fetchServiceTimes(
  branchId: number,
  q: { from: string; to: string },
): Promise<ServiceTimeReport> {
  const p = new URLSearchParams(q)
  return web<ServiceTimeReport>(`/branches/${branchId}/reports/service-times?${p}`)
}

export function formatDuration(seconds: number | null): string {
  if (seconds === null) return '—'
  const m = Math.floor(seconds / 60)
  const s = seconds % 60
  return m ? `${m} phút ${s} giây` : `${s} giây`
}
