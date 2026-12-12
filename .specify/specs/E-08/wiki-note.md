# Ghi chú wiki: E-08

- Đã làm: khu "Tùy chọn" trên màn `/admin/sold-out` (FE): công tắc Đang bán / Tạm hết cho từng tùy chọn theo chi nhánh đang chọn, dùng API E-07.
- File chính: `app/fe/src/lib/optionSoldOut.ts`, `app/fe/src/views/admin/SoldOutView.vue`, test `__tests__/sold-out-view.spec.ts`.
- Quyết định: danh sách lấy từ `fetchOptionGroups` (GET /menu/option-groups); ô tìm lọc cả tùy chọn/nhóm; UI chỉ đổi sau khi API thành công.
- Chưa làm: ẩn tùy chọn hết ở menu khách.
- Wiki nên cập nhật: trang FE admin / lộ trình M1 (E-08 xong), `app/fe/CLAUDE.md` mục màn báo hết món.
- Bằng chứng: `.specify/specs/E-08/evidence/test.log` (lint, type-check, vitest 387 qua).
