# Danh sách Task: QR chung chi nhánh (chỉ xem menu)

**Mã PBI**: D-09
**Nguồn**: plan.md, spec.md, contracts/branch-menu.md, research.md, quickstart.md

## Pha 1: Setup

- [X] T001 Xác nhận phụ thuộc D-07/F-03 đã xong, đọc hợp đồng `.specify/specs/D-09/contracts/branch-menu.md` và tạo thư mục `.specify/specs/D-09/evidence/`

## Pha 2: Foundational (BE — API menu chỉ xem theo mã chi nhánh)

- [X] T002 [P] [US1] Viết test tích hợp `app/be/tests/customer_branch_menu.rs`: 200 trả `branch` + `categories` đúng món/giá/tình trạng chi nhánh; mã không tồn tại → 404 `invalid_branch_code`; chi nhánh `paused`/`closed` → 409 `branch_unavailable`; không tạo bản ghi `table_sessions`
- [X] T003 [US1] Thêm handler `branch_menu` + struct `BranchMenu` tại `app/be/src/http/handlers/customer_menu.rs` (tìm chi nhánh theo `code`, trả `{branch:{id,code,name}, categories}` từ `menu_cache::for_branch`)
- [X] T004 [US1] Đăng ký route công khai `GET /customer/branches/{code}/menu` tại `app/be/src/routes/api/customer.rs`

## Pha 3: User Story 1 - Khách xem menu chỉ xem qua QR chung (Ưu tiên: P1) 🎯 MVP

**Mục tiêu**: Mở `/m/b/<mã-chi-nhánh>` thì thấy thực đơn thật của chi nhánh, không có nút gọi món/giỏ hàng/gọi nhân viên.
**Tiêu chí kiểm thử độc lập**: test `app/fe/src/__tests__/branch-menu.spec.ts` (mock API) và `qr.spec.ts`; BE test T002.

- [X] T005 [P] [US1] Viết test `app/fe/src/__tests__/branch-menu.spec.ts`: `fetchBranchMenu` gọi đúng URL có mã hóa; view hiện tên chi nhánh + món, tìm món bỏ dấu; không có nút gọi món/xem giỏ/gọi nhân viên; bấm món không mở bảng chi tiết; lỗi `branch_unavailable`/`invalid_branch_code`/mạng
- [X] T006 [US1] Thêm type `BranchMenu` + `fetchBranchMenu(code)` gọi `GET /customer/branches/{code}/menu` (mã hóa `code`) tại `app/fe/src/lib/customerMenu.ts`
- [X] T007 [US1] Thêm `branchQrUrl(origin, branchCode)` = `<origin>/m/b/<branchCode>` tại `app/fe/src/lib/tables.ts` và test trong `app/fe/src/__tests__/qr.spec.ts`
- [X] T008 [US1] Ẩn dòng "Bàn …" trong `app/fe/src/components/customer/MenuHeader.vue` khi `header.table.name` rỗng
- [X] T009 [US1] Tạo `app/fe/src/views/customer/BranchMenuView.vue`: tải menu theo `route.params.branchCode`, trạng thái đang tải/lỗi có "Thử lại", thành công thì `MenuHeader` + ô tìm món + `CategoryBar` + `MenuItemList :branch-open="false"`, ghi chú "Chỉ xem thực đơn", không `ItemDetailSheet`/`CustomerFooter`
- [X] T010 [US1] Thêm route con `b/:branchCode` (`customer-branch-menu`) tại `app/fe/src/router/customer.ts`

## Pha 4: User Story 2 - Quản lý tải QR chung chi nhánh (Ưu tiên: P2)

**Mục tiêu**: Ở màn bàn, chủ quán/quản lý tải được QR chung PNG/SVG của chi nhánh đang chọn.
**Tiêu chí kiểm thử độc lập**: test `table-view.spec.ts` (mock `downloadQr`) và `qr.spec.ts`.

- [X] T011 [P] [US2] Bổ sung test `app/fe/src/__tests__/table-view.spec.ts`: bấm "Tải QR chi nhánh" PNG/SVG gọi `downloadQr` với URL `<origin>/m/b/<mã-chi-nhánh>` và tên `chi-nhanh`
- [X] T012 [US2] Thêm nút "Tải QR chi nhánh" (PNG/SVG) ở thanh công cụ `app/fe/src/views/admin/TableListView.vue` dùng `branchQrUrl` + `downloadQr`, hiển thị khi có chi nhánh đang chọn

## Pha cuối: Polish & Cross-cutting

- [X] T013 Cập nhật `docs/nghiep-vu.md` mục 5: đường dẫn QR chung `/m/b/<mã-chi-nhánh>`, API menu chỉ xem theo mã chi nhánh, nút tải QR chung ở màn bàn (và đồng bộ đường dẫn QR bàn `/m/t/<token>` đã làm ở F-03 nếu phù hợp)
- [X] T014 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (BE); `npm run build`, `npm run test:unit`, `npm run lint` (FE)
- [X] T015 Ghi `.specify/specs/D-09/evidence/testcases.md` (+ ảnh `evidence/result.png` nếu chụp được UI bằng `agent-browser`) và `.specify/specs/D-09/wiki-note.md`

## Sơ đồ phụ thuộc

```text
T001 → T002 → T003 → T004
T001 → T005 → T009 → T010
T006, T007, T008 → T009
T007 → T011 → T012
T002..T012 → T013 → T014 → T015
```

## Ví dụ chạy song song

```text
# Trong US1, các task khác file có thể làm cùng lúc sau khi T005 xong:
T006 [US1] lib/customerMenu.ts
T007 [US1] lib/tables.ts + qr.spec.ts
T008 [US1] components/customer/MenuHeader.vue
```

## Chiến lược triển khai

- **MVP**: User Story 1 (BE endpoint + trang `/m/b/:branchCode` chỉ xem).
- **Giao hàng tăng dần**: US1 → US2 (nút tải QR chi nhánh) → Polish/tài liệu/bằng chứng.
