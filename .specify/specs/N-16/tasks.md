# Danh sách task: Layout khách theo prototype

**Mã PBI**: N-16
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [x] T001 Tạo thư mục `app/fe/src/layouts/` và `app/fe/src/components/customer/`

## Pha 2: Foundational

- [x] T002 Tạo `app/fe/src/layouts/useCustomerShell.ts`: state `subtitle`, bộ đếm footer, hàm đăng ký/hủy footer (FR-002, FR-004)
- [x] T003 [P] Thêm prop `compact` (nút icon tuần hoàn sáng/tối/hệ thống) vào `app/fe/src/components/ThemeToggle.vue`, giữ hành vi mặc định (FR-002)

## Pha 3: User Story 1 - Khung màn hình khách (Ưu tiên: P1)

**Mục tiêu**: mọi route `/m/...` dùng chung đầu trang + vùng cuộn + thanh dưới, đẹp ở 390 px.
**Tiêu chí kiểm thử độc lập**: mở `/m` ở 390/820/1280 px, sáng/tối; cuộn thấy đầu/chân cố định.

- [x] T004 [US1] Tạo `app/fe/src/layouts/CustomerLayout.vue` (SCSS BEM `sora-customer-*`): header sticky, vùng `<router-view>` cuộn, thanh dưới có đệm safe-area, khung ≤420 px căn giữa ở ≥768 px (FR-001, 002, 003, 005, 006, 007, 008)
- [x] T005 [P] [US1] Tạo `app/fe/src/components/customer/CustomerFooter.vue` (Teleport vào thanh dưới, ẩn thanh dưới khi không có footer) (FR-004)
- [x] T006 [US1] Sửa `app/fe/src/router/customer.ts`: route cha `/m` dùng CustomerLayout, con `customer-home` giữ tên (FR-001, 005)
- [x] T007 [US1] Cập nhật `app/fe/src/views/placeholder/CustomerHomeView.vue`: đặt subtitle mẫu, nội dung dài mẫu, footer mẫu (FR-009)
- [x] T008 [P] [US1] Test `app/fe/src/__tests__/customerLayout.spec.ts`: hiển thị brand/subtitle, ẩn subtitle khi rỗng, footer hiện/ẩn, route `/m` render trong layout; cập nhật `router.spec.ts` nếu cần

## Pha cuối: Polish & Cross-cutting

- [x] T009 Chạy `npm run build`, `npm run test:unit`, `npm run lint`, `npm run format`
- [x] T010 Chụp ảnh 390/820/1280 px sáng/tối, ghi `evidence/test-cases.md` + `test-output.txt` (đã dọn) trong `.specify/specs/N-16/evidence/`
- [x] T011 Cập nhật `app/fe/CLAUDE.md` (mục layout khách)

## Sơ đồ phụ thuộc

T001 → T002/T003 → T004/T005 → T006 → T007 → T008 → T009 → T010 → T011.

## Chiến lược triển khai

- MVP: toàn bộ User Story 1 (hạng mục chỉ có một story).
- Song song: T003 với T002; T005 với T004; T008 sau khi T007 xong.
