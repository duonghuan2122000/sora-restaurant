import { web } from '@/lib/api'

/** Một dòng của hợp đồng R-04. */
export interface TopItem {
  item_id: number
  name: string
  category_id: number | null
  qty: number
  revenue: number
}

export interface TopItemsQuery {
  from: string
  to: string
  sort: 'best' | 'worst'
  by: 'qty' | 'revenue'
  categoryId?: number | null
  hourFrom: number
  hourTo: number
}

/** Khớp BE: 0 <= hour_from < hour_to <= 24. */
export function validateHours(hourFrom: number, hourTo: number): string {
  const ok = Number.isInteger(hourFrom) && Number.isInteger(hourTo)
  if (!ok || hourFrom < 0 || hourTo > 24 || hourFrom >= hourTo) {
    return 'Khung giờ không hợp lệ: giờ bắt đầu phải nhỏ hơn giờ kết thúc (0–24).'
  }
  return ''
}

export async function fetchTopItems(branchId: number, q: TopItemsQuery): Promise<TopItem[]> {
  const p = new URLSearchParams({
    from: q.from,
    to: q.to,
    sort: q.sort,
    by: q.by,
    hour_from: String(q.hourFrom),
    hour_to: String(q.hourTo),
  })
  if (q.categoryId) p.set('category_id', String(q.categoryId))
  const res = await web<{ items: TopItem[] }>(`/branches/${branchId}/reports/top-items?${p}`)
  return res.items
}
