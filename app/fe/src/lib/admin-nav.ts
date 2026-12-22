import type { Component } from 'vue'
import {
  BarChart3,
  BadgePercent,
  Bell,
  Building2,
  ChefHat,
  CircleX,
  ClipboardList,
  ClipboardCheck,
  DoorClosed,
  HandPlatter,
  LayoutDashboard,
  ListTree,
  MapPin,
  PackageX,
  Palette,
  QrCode,
  SlidersHorizontal,
  Timer,
  Trophy,
  UtensilsCrossed,
  Users,
} from 'lucide-vue-next'

export interface AdminNavItem {
  label: string
  to: string
  icon: Component
  /** Chỉ chủ chuỗi thấy mục này. */
  ownerOnly?: boolean
  /** Chỉ chủ chuỗi và quản lý thấy mục này. */
  managementOnly?: boolean
}

/** Mục điều hướng của bề mặt quản trị. Mục chưa có route sẽ hiển thị mờ. */
export const adminNav: AdminNavItem[] = [
  { label: 'Tổng quan', to: '/admin', icon: LayoutDashboard },
  { label: 'Thực đơn', to: '/admin/menu', icon: UtensilsCrossed },
  { label: 'Danh mục', to: '/admin/menu/categories', icon: ListTree, ownerOnly: true },
  { label: 'Tùy chọn', to: '/admin/menu/option-groups', icon: SlidersHorizontal, ownerOnly: true },
  { label: 'Món ăn', to: '/admin/menu/items', icon: UtensilsCrossed, ownerOnly: true },
  {
    label: 'Món chờ duyệt',
    to: '/admin/menu/pending-approvals',
    icon: ClipboardCheck,
    ownerOnly: true,
  },
  { label: 'Sửa giá hàng loạt', to: '/admin/menu/bulk-price', icon: BadgePercent, ownerOnly: true },
  {
    label: 'Menu chi nhánh',
    to: '/admin/menu/branch',
    icon: UtensilsCrossed,
    managementOnly: true,
  },
  { label: 'Món riêng', to: '/admin/menu/own-items', icon: ChefHat, managementOnly: true },
  { label: 'Báo hết món', to: '/admin/sold-out', icon: PackageX },
  { label: 'Thương hiệu', to: '/admin/brand', icon: Palette, ownerOnly: true },
  { label: 'Chi nhánh', to: '/admin/branches', icon: Building2, managementOnly: true },
  { label: 'Khu vực', to: '/admin/areas', icon: MapPin, managementOnly: true },
  { label: 'Bàn', to: '/admin/tables', icon: QrCode },
  { label: 'Sơ đồ bàn', to: '/admin/table-map', icon: QrCode },
  { label: 'Đóng / mở lại bàn', to: '/admin/table-sessions', icon: DoorClosed },
  { label: 'Nhân viên', to: '/admin/staff', icon: Users, managementOnly: true },
  { label: 'Đơn chờ xác nhận', to: '/admin/orders', icon: ClipboardList },
  { label: 'Chờ bưng', to: '/admin/ready', icon: HandPlatter },
  { label: 'Yêu cầu gọi nhân viên', to: '/admin/service-requests', icon: Bell },
  { label: 'Báo cáo', to: '/admin/reports', icon: BarChart3 },
  { label: 'Toàn chuỗi', to: '/admin/reports/chain', icon: BarChart3, ownerOnly: true },
  { label: 'Top món', to: '/admin/reports/top-items', icon: Trophy, managementOnly: true },
  { label: 'Hủy món', to: '/admin/reports/cancellations', icon: CircleX, managementOnly: true },
  {
    label: 'Thời gian phục vụ',
    to: '/admin/reports/service-times',
    icon: Timer,
    managementOnly: true,
  },
]
