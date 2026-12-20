import { api } from '@/lib/api'

/** Hình dạng JSON menu khách theo hợp đồng E-11 (`GET /api/customer/sessions/{token}/menu`). */
export interface MenuItem {
  id: number
  category_id: number
  name: string
  price: number
  compare_price: number | null
  station: string
  sold_out: boolean
  /** BR-08: `false` = ngoài khung giờ bán (mặc định true). */
  available_now?: boolean
  /** Giờ bắt đầu bán, ví dụ "6:00"; hiện khi `available_now=false`. */
  sale_from?: string | null
  description?: string | null
  image_url?: string | null
  /** Nhãn hiển thị: Món mới, Bán chạy, Cay, Chay. */
  labels?: string[]
  /** Nhóm tùy chọn (C-11); mỗi nhóm chọn từ `min_select` đến `max_select`. */
  option_groups?: OptionGroup[]
  /** Khung giờ bán `HH:MM` giờ VN; `null` = cả ngày. */
  window?: [string, string] | null
}

export interface OptionGroup {
  id: number
  name: string
  min_select: number
  max_select: number
  options: { id: number; name: string; price_delta: number; sold_out?: boolean }[]
}

const VN_TIME = new Intl.DateTimeFormat('en-GB', {
  timeZone: 'Asia/Ho_Chi_Minh',
  hour: '2-digit',
  minute: '2-digit',
  hourCycle: 'h23',
})

/** BR-08: menu được cache ở server nên khách tự so khung giờ; cùng quy tắc `in_window` của BE (qua nửa đêm). */
export function withWindows<T extends CustomerMenu>(menu: T, now = new Date()): T {
  const t = VN_TIME.format(now)
  return {
    ...menu,
    categories: menu.categories.map((c) => ({
      ...c,
      items: c.items.map((i) => {
        if (!i.window) return i
        const [from, to] = i.window
        const open = from <= to ? t >= from && t < to : t >= from || t < to
        return { ...i, available_now: open, sale_from: from }
      }),
    })),
  }
}

/** Món gọi được = còn hàng, trong khung giờ bán, và chi nhánh đang mở (BR-07, BR-08). */
export const isOrderable = (i: MenuItem, branchOpen = true) =>
  branchOpen && !i.sold_out && i.available_now !== false

export interface MenuCategory {
  id: number
  name: string
  items: MenuItem[]
}

export interface CustomerMenu {
  categories: MenuCategory[]
}

/** D-09: menu chỉ xem theo mã chi nhánh (`GET /api/customer/branches/{code}/menu`). */
export interface BranchMenu extends CustomerMenu {
  branch: { id: number; code: string; name: string }
}

export async function fetchBranchMenu(code: string): Promise<BranchMenu> {
  return withWindows(await api<BranchMenu>(`/customer/branches/${encodeURIComponent(code)}/menu`))
}

/** E-11: menu của phiên bàn (chi nhánh suy ra từ token). Chưa áp khung giờ — nơi dùng gọi `withWindows`. */
export function fetchSessionMenu(token: string): Promise<CustomerMenu> {
  return api<CustomerMenu>(`/customer/sessions/${encodeURIComponent(token)}/menu`)
}

/** Dữ liệu đầu trang menu khách (F-05): thương hiệu, chi nhánh, bàn, giờ mở cửa, thông báo. */
export interface MenuHeader {
  brand: { name: string; logo_url: string | null }
  branch: { name: string }
  table: { name: string }
  /** Giờ hôm nay dạng chuỗi hiển thị; `null` = chưa cấu hình (mở cả ngày). */
  hours_text: string | null
  open: boolean
  /** Dòng giờ mở tiếp theo khi đang đóng, ví dụ "Mở lại 10:00 Thứ Hai". */
  next_open_text: string | null
  /** Ghi chú/thông báo của chi nhánh (Wi-Fi, khuyến mãi...). */
  notice: string | null
}

export const fakeMenuHeader: MenuHeader = {
  brand: { name: 'Sora Restaurant', logo_url: null },
  branch: { name: 'Sora Quận 1' },
  table: { name: '12' },
  hours_text: '10:00 – 22:00',
  open: true,
  next_open_text: null,
  notice: 'Wi-Fi: sora-guest / mật khẩu 12345678',
}
