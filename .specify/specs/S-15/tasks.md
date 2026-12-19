# Danh sách Task: Thêm món hộ khách

**Mã PBI**: S-15
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [x] T001 [P] Tạo thư mục evidence cho bằng chứng kiểm thử tại .specify/specs/S-15/evidence/

## Pha 2: Foundational

- [x] T002 Tách helper dùng chung `create_batch` và thêm handler `staff_create` trong app/be/src/http/handlers/orders.rs
- [x] T003 Đăng ký route POST /branches/{branch}/sessions/{id}/orders trong nhóm SERVICE tại app/be/src/routes/web.rs
- [x] T004 Viết test BE app/be/tests/staff_order.rs (source=staff, idempotency, phiên đóng 409, khác chi nhánh 404/403, 422 theo dòng, kitchen 403, auto_confirm)

## Pha 3: User Story 1 - Thêm món hộ khách (Ưu tiên: P1)

**Mục tiêu**: Nhân viên thêm món vào phiên đang mở từ sơ đồ bàn bằng menu + giỏ của khách.
**Tiêu chí kiểm thử độc lập**: Gọi API tạo lượt `source=staff`; trên UI thêm món vào giỏ, gửi thành công, giỏ xóa.

- [x] T005 [US1] Thêm `submitStaffOrder` tại app/fe/src/lib/tableOrders.ts (dùng lại kiểu `CreatedOrder`, `CartLine`, `parseLineIssues`)
- [x] T006 [US1] Tạo màn `SessionOrderView.vue` tại app/fe/src/views/admin/SessionOrderView.vue dùng lại menu + giỏ của F; thêm route `/admin/sessions/:id/order` tại app/fe/src/router/admin.ts
- [x] T007 [US1] Thêm nút "Thêm món" cho bàn có phiên tại app/fe/src/views/admin/TableMapView.vue
- [x] T008 [US1] Viết test FE app/fe/src/__tests__/session-order.spec.ts và cập nhật app/fe/src/__tests__/table-move.spec.ts

## Pha cuối: Polish & Cross-cutting

- [x] T009 Chạy cargo fmt/clippy/test BE, npm run test:unit/build/lint FE; ghi .specify/specs/S-15/evidence/testcases.md (và ảnh nếu chụp được) + .specify/specs/S-15/wiki-note.md

## Sơ đồ phụ thuộc

```text
Setup → Foundational (BE) → US1 (FE) → Polish
```

## Chiến lược triển khai

- MVP đề xuất: User Story 1 (BE + FE cho thêm món hộ khách).
- Giao hàng tăng dần: API + test → màn FE + nút từ sơ đồ bàn → kiểm tra tổng thể và bằng chứng.
