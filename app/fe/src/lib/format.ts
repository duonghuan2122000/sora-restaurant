// Định dạng tiền VNĐ, giờ, ngày dùng chung cho toàn bộ FE.
// Múi giờ hiển thị cố định là Việt Nam; giá trị rỗng/không hợp lệ hiện "—".

const EMPTY = '—'
const TIME_ZONE = 'Asia/Ho_Chi_Minh'

const dateTimeParts = new Intl.DateTimeFormat('en-GB', {
  timeZone: TIME_ZONE,
  hourCycle: 'h23',
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
  hour: '2-digit',
  minute: '2-digit',
})

/** Tiền VNĐ (số nguyên): 45000 → "45.000 đ". */
export function formatVnd(amount: number | string | null | undefined): string {
  if (amount === null || amount === undefined || amount === '') return EMPTY
  const n = Number(amount)
  if (!Number.isFinite(n)) return EMPTY
  const rounded = Math.round(Math.abs(n))
  const grouped = String(rounded).replace(/\B(?=(\d{3})+(?!\d))/g, '.')
  return `${n < 0 && rounded !== 0 ? '-' : ''}${grouped} đ`
}

/** Giờ không đệm số 0: "06:00" / "06:00:00" → "6:00". */
function formatClock(hour: number, minute: number): string {
  return `${hour}:${String(minute).padStart(2, '0')}`
}

function parseClockString(value: string): [number, number] | null {
  const m = /^(\d{1,2}):(\d{2})(?::\d{2})?$/.exec(value.trim())
  if (!m) return null
  const h = Number(m[1])
  const min = Number(m[2])
  if (h > 23 || min > 59) return null
  return [h, min]
}

function toDate(value: Date | string | number): Date | null {
  const d = value instanceof Date ? value : new Date(value)
  return Number.isNaN(d.getTime()) ? null : d
}

function partsOf(value: Date | string | number | null | undefined) {
  if (value === null || value === undefined || value === '') return null
  const d = toDate(value)
  if (!d) return null
  const p: Record<string, string> = {}
  for (const part of dateTimeParts.formatToParts(d)) p[part.type] = part.value
  return p
}

/** Giờ từ chuỗi "HH:mm[:ss]" hoặc thời điểm (theo giờ Việt Nam): → "6:00", "18:30". */
export function formatTime(value: Date | string | number | null | undefined): string {
  if (typeof value === 'string') {
    const clock = parseClockString(value)
    if (clock) return formatClock(clock[0], clock[1])
  }
  const p = partsOf(value)
  return p ? formatClock(Number(p.hour), Number(p.minute)) : EMPTY
}

/** Ngày "dd/MM/yyyy" theo giờ Việt Nam. */
export function formatDate(value: Date | string | number | null | undefined): string {
  const p = partsOf(value)
  return p ? `${p.day}/${p.month}/${p.year}` : EMPTY
}

/** Ngày giờ "HH:mm dd/MM/yyyy" theo giờ Việt Nam. */
export function formatDateTime(value: Date | string | number | null | undefined): string {
  const p = partsOf(value)
  return p ? `${p.hour}:${p.minute} ${p.day}/${p.month}/${p.year}` : EMPTY
}

/** Khung giờ: ("06:00", "10:00") → "6:00–10:00". */
export function formatTimeRange(
  from: Date | string | number | null | undefined,
  to: Date | string | number | null | undefined,
): string {
  const a = formatTime(from)
  const b = formatTime(to)
  return a === EMPTY || b === EMPTY ? EMPTY : `${a}–${b}`
}

/** Nhãn món ngoài khung giờ bán: "06:00" → "Bán từ 6:00". */
export function formatSellFrom(from: Date | string | number | null | undefined): string {
  const a = formatTime(from)
  return a === EMPTY ? EMPTY : `Bán từ ${a}`
}
