# Ghi chú wiki: E-06

- Đã làm: màn `/admin/sold-out` (FE) báo hết món nhanh theo chi nhánh đang làm việc, dùng API E-05.
- File chính: `app/fe/src/views/admin/SoldOutView.vue`, `app/fe/src/lib/soldOut.ts`, route `admin-sold-out` trong `router/admin.ts`, mục "Báo hết món" trong `lib/admin-nav.ts`, test `__tests__/sold-out-view.spec.ts`.
- Quyết định: màn riêng mở cho mọi vai trò có chi nhánh (kể cả staff/kitchen), tách khỏi "Menu chi nhánh" (managementOnly); UI chỉ đổi sau khi API thành công; có ô tìm bỏ dấu.
- Chưa làm: tùy chọn hết (E-08), tự mở bán lại (E-12), lọc theo danh mục; kitchen chưa có đường dẫn từ KDS tới màn này.
- Wiki nên cập nhật: trang FE admin / lộ trình M1 (E-06 xong), `app/fe/CLAUDE.md` thêm mục "Màn báo hết món (E-06)".
- Bằng chứng: `.specify/specs/E-06/evidence/` (build, test 335 qua, lint).
