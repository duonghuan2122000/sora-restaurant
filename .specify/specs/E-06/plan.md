# Kế hoạch: E-06

- `app/fe/src/lib/soldOut.ts`: `fetchSoldOut`, `setSoldOut`, `soldOutSet` theo hợp đồng E-05.
- `app/fe/src/views/admin/SoldOutView.vue`: mẫu theo `BranchMenuView.vue` (món bằng `fetchMenuItems`), công tắc `role="switch"` cao ≥ 3rem, ô tìm bỏ dấu.
- Route `admin-sold-out` trong `router/admin.ts` (không hạn chế vai trò); mục "Báo hết món" trong `lib/admin-nav.ts`.
- Test `app/fe/src/__tests__/sold-out-view.spec.ts`.
- Quyết định: màn riêng, không gộp vào "Menu chi nhánh" (chỉ quản lý) vì staff/kitchen cũng cần; chỉ đổi UI sau khi API thành công (lỗi thì giữ trạng thái cũ).
