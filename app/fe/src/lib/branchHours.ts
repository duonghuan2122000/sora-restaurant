import { web } from '@/lib/api'

/** Giờ mở cửa + ngày nghỉ theo hợp đồng B-06 (`/branches/{id}/hours`). */
export const WEEKDAYS = [
  { key: 'mon', label: 'Thứ Hai' },
  { key: 'tue', label: 'Thứ Ba' },
  { key: 'wed', label: 'Thứ Tư' },
  { key: 'thu', label: 'Thứ Năm' },
  { key: 'fri', label: 'Thứ Sáu' },
  { key: 'sat', label: 'Thứ Bảy' },
  { key: 'sun', label: 'Chủ nhật' },
] as const

export type WeekdayKey = (typeof WEEKDAYS)[number]['key']
export interface Shift {
  open: string
  close: string
}
export type OpeningHours = Record<WeekdayKey, Shift[]>

export interface BranchHours {
  /** `null` = chưa cấu hình, mở cả ngày. */
  opening_hours: OpeningHours | null
  holidays: string[]
  open: boolean
  next_open: { at: number; date: string; time: string; weekday: number } | null
}

/** Dữ liệu form: `configured=false` nghĩa là gửi `null` (mở cả ngày). */
export interface HoursForm {
  configured: boolean
  days: Record<WeekdayKey, Shift[]>
  holidays: string[]
}

const emptyDays = (): Record<WeekdayKey, Shift[]> => ({
  mon: [],
  tue: [],
  wed: [],
  thu: [],
  fri: [],
  sat: [],
  sun: [],
})

export function hoursToForm(h: BranchHours): HoursForm {
  const days = emptyDays()
  if (h.opening_hours) {
    for (const { key } of WEEKDAYS) days[key] = (h.opening_hours[key] ?? []).map((s) => ({ ...s }))
  }
  return { configured: h.opening_hours !== null, days, holidays: [...h.holidays] }
}

const HM_RE = /^([01]\d|2[0-3]):[0-5]\d$/
const DATE_RE = /^(\d{4})-(\d{2})-(\d{2})$/

export function isValidDate(s: string): boolean {
  const m = DATE_RE.exec(s)
  if (!m) return false
  const [y, mo, d] = [Number(m[1]), Number(m[2]), Number(m[3])]
  const dt = new Date(Date.UTC(y, mo - 1, d))
  return dt.getUTCFullYear() === y && dt.getUTCMonth() === mo - 1 && dt.getUTCDate() === d
}

const toMin = (s: string) => Number(s.slice(0, 2)) * 60 + Number(s.slice(3))

/** Kiểm nhanh phía client; khóa lỗi khớp máy chủ (`opening_hours.mon`, `holidays`). */
export function validateHours(form: HoursForm): Record<string, string[]> {
  const errors: Record<string, string[]> = {}
  if (form.configured) {
    for (const { key } of WEEKDAYS) {
      const shifts = form.days[key]
      if (shifts.length > 4) {
        errors[`opening_hours.${key}`] = ['Tối đa 4 ca mỗi ngày.']
        continue
      }
      if (shifts.some((s) => !HM_RE.test(s.open) || !HM_RE.test(s.close))) {
        errors[`opening_hours.${key}`] = ['Mỗi ca cần giờ mở và giờ đóng hợp lệ.']
        continue
      }
      if (shifts.some((s) => s.open === s.close)) {
        errors[`opening_hours.${key}`] = ['Giờ mở và giờ đóng không được trùng nhau.']
        continue
      }
      const sorted = [...shifts].sort((a, b) => toMin(a.open) - toMin(b.open))
      const end = (s: Shift) => (toMin(s.close) <= toMin(s.open) ? toMin(s.close) + 1440 : toMin(s.close))
      if (sorted.some((s, i) => i > 0 && end(sorted[i - 1]!) > toMin(s.open))) {
        errors[`opening_hours.${key}`] = ['Các ca trong cùng một ngày không được chồng lên nhau.']
      }
    }
  }
  if (form.holidays.some((d) => !isValidDate(d))) errors.holidays = ['Có ngày nghỉ không hợp lệ.']
  return errors
}

export function buildHoursPayload(form: HoursForm): Record<string, unknown> {
  return {
    opening_hours: form.configured ? form.days : null,
    holidays: [...new Set(form.holidays)].sort(),
  }
}

export const fetchBranchHours = (branchId: number) => web<BranchHours>(`/branches/${branchId}/hours`)

export function saveBranchHours(branchId: number, form: HoursForm): Promise<BranchHours> {
  return web<BranchHours>(`/branches/${branchId}/hours`, {
    method: 'PUT',
    body: JSON.stringify(buildHoursPayload(form)),
  })
}
