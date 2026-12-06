# Kế hoạch triển khai: C-06 Danh sách món của menu chung

**Mã PBI**: C-06 · **Làn**: FE (không đổi BE — dùng `GET /menu/items?category_id=&status=&q=` của C-05)

## File thêm mới

- `app/fe/src/lib/menuItems.ts` — kiểu `MenuItem`, nhãn tiếng Việt cho trạng thái/trạm, `fetchMenuItems(filter)` ghép query bỏ trống, `formatItemStatus`/`formatStation`.
- `app/fe/src/views/admin/MenuItemListView.vue` — màn danh sách: thanh lọc (danh mục, trạng thái, tìm), danh sách dòng món, các trạng thái rỗng / không khớp / lỗi.
- `app/fe/src/__tests__/menu-items.spec.ts` — test hàm lib (ghép query, nhãn).
- `app/fe/src/__tests__/menu-item-list-view.spec.ts` — test màn (lọc gọi đúng API, hiển thị, trạng thái rỗng/lỗi).

## File sửa

- `app/fe/src/router/admin.ts` — thêm route `menu/items` (`name: admin-menu-items`, `meta: { ownerOnly: true }`).
- `app/fe/src/lib/admin-nav.ts` — thêm mục "Món ăn" → `/admin/menu/items`, `ownerOnly: true` (đặt ngay dưới "Danh mục").

## Quyết định kỹ thuật

- Lọc phía máy chủ: mỗi thay đổi bộ lọc gọi lại API; không lọc lại trên client (đúng FR-005).
- Danh mục cho bộ lọc lấy bằng `fetchCategories()` có sẵn ở `lib/categories.ts`.
- Giá dùng `formatVnd` có sẵn trong `lib/format.ts`.
- Tên trạng thái/trạm đặt cố định trong `menuItems.ts` (API trả mã: `on_sale|sold_out|hidden`, `kitchen|bar|counter`).
- Chuỗi tìm: cắt khoảng trắng, rỗng thì không gửi `q`.
- Không debounce (giả định trong spec).

## Rủi ro / BR liên quan

- Race khi đổi bộ lọc nhanh: chỉ giữ kết quả của yêu cầu mới nhất (bỏ kết quả cũ nếu đã có yêu cầu mới hơn).
- Quyền: chỉ Owner (FR-009), theo đúng cơ chế `ownerOnly` và mục điều hướng đã có.
- Lỗi máy chủ: hiện thông báo + "Thử lại", không xóa bộ lọc.

## Kiểm thử & bằng chứng

- Unit/component test bằng Vitest (`app/fe`), chụp kết quả vào `.specify/specs/C-06/evidence/`.
