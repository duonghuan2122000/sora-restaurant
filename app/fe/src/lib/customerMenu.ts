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
  /** Biến thể (size): chọn đúng 1, bắt buộc. `price` là giá của biến thể. */
  variants?: { id: number; name: string; price: number; sold_out?: boolean }[]
  /** Topping/thêm: chọn từ `topping_min` đến `topping_max` (mặc định 0 và số topping). */
  toppings?: { id: number; name: string; price_delta: number; sold_out?: boolean }[]
  topping_min?: number
  topping_max?: number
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

export function fetchBranchMenu(code: string): Promise<BranchMenu> {
  return api<BranchMenu>(`/customer/branches/${encodeURIComponent(code)}/menu`)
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

/** Dữ liệu giả dùng chung cho các màn hình menu khách trong lúc chưa nối API thật (F-05…F-12). */
export const fakeCustomerMenu: CustomerMenu = {
  categories: [
    {
      id: 1,
      name: 'Khai vị',
      items: [
        {
          id: 101,
          category_id: 1,
          name: 'Gỏi cuốn tôm thịt',
          price: 45000,
          compare_price: null,
          station: 'quay',
          sold_out: false,
          description: 'Tôm, thịt, rau sống cuốn bánh tráng, chấm tương.',
          labels: ['Bán chạy'],
        },
        {
          id: 102,
          category_id: 1,
          name: 'Chả giò',
          price: 55000,
          compare_price: 65000,
          station: 'bep',
          sold_out: true,
        },
      ],
    },
    {
      id: 2,
      name: 'Món chính',
      items: [
        {
          id: 201,
          category_id: 2,
          name: 'Bún bò Huế',
          price: 59000,
          compare_price: null,
          station: 'bep',
          sold_out: false,
          labels: ['Cay', 'Món mới'],
          variants: [
            { id: 1, name: 'Nhỏ', price: 59000 },
            { id: 2, name: 'Lớn', price: 69000 },
          ],
          toppings: [
            { id: 11, name: 'Thêm giò', price_delta: 10000 },
            { id: 12, name: 'Thêm chả', price_delta: 8000 },
          ],
          topping_max: 2,
        },
        {
          id: 202,
          category_id: 2,
          name: 'Cơm sườn nướng',
          price: 65000,
          compare_price: 75000,
          station: 'bep',
          sold_out: false,
        },
      ],
    },
  ],
}
