# Tasks: C-06 Danh sách món của menu chung

**Mã PBI**: C-06 · Nguồn: [spec.md](spec.md), [plan.md](plan.md)

- [X] T001 Tạo `app/fe/src/lib/menuItems.ts`: kiểu `MenuItem`, `MenuItemFilter`, nhãn trạng thái (`on_sale`→Đang bán, `sold_out`→Tạm hết, `hidden`→Ẩn) và trạm (`kitchen`→Bếp, `bar`→Bar, `counter`→Quầy), `fetchMenuItems(filter)` ghép query bỏ trống và cắt `q` (FR-001, FR-004)
- [X] T002 [P] Test `app/fe/src/__tests__/menu-items.spec.ts`: ghép query (bỏ trống, `q` đã cắt, rỗng không gửi), nhãn trạng thái/trạm
- [X] T003 Tạo `app/fe/src/views/admin/MenuItemListView.vue`: thanh lọc danh mục/trạng thái/tìm, danh sách dòng món (tên, danh mục, giá VNĐ, giá gốc, trạm, trạng thái), trạng thái đang tải/rỗng/không khớp/lỗi + "Thử lại" (FR-002..FR-008, FR-010)
- [X] T004 Xử lý race khi đổi bộ lọc nhanh: chỉ áp dụng kết quả của yêu cầu mới nhất trong `MenuItemListView.vue`
- [X] T005 Thêm route `menu/items` (`admin-menu-items`, `ownerOnly`) vào `app/fe/src/router/admin.ts` và mục "Món ăn" ownerOnly vào `app/fe/src/lib/admin-nav.ts` (FR-009)
- [X] T006 [P] Test `app/fe/src/__tests__/menu-item-list-view.spec.ts`: hiển thị dòng món, lọc danh mục/trạng thái/tìm gọi đúng tham số, kết hợp AND, không khớp, menu trống, lỗi + thử lại (SC-002, SC-004)
- [X] T007 Chạy kiểm tra: `cd app/fe && npm run test:unit -- --run` (hoặc lệnh test có sẵn) và type-check/lint; ghi kết quả tóm tắt vào `.specify/specs/C-06/evidence/test-output.txt` (đã dọn)
- [X] T008 Viết `.specify/specs/C-06/evidence/test-cases.md`: bảng ca kiểm thử ánh xạ tới kịch bản chấp nhận 1–9 của spec
- [ ] T009 Chụp bằng chứng giao diện màn danh sách (nếu có công cụ chụp sẵn trong repo; nếu không, ghi lý do vào test-cases.md)
