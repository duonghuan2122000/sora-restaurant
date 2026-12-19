# Danh sách Task: Khách tự hủy món Chờ xác nhận

**Mã PBI**: H-08
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Chuẩn bị môi trường test BE/FE (`.env.testing`, `npm install`) tại `app/be/`, `app/fe/`

## Pha 2: Foundational

- [X] T002 Viết test BE cho hủy món Chờ xác nhận tại `app/be/tests/cancel_order_item.rs` (hủy thành công + lý do + tổng giảm; cooking/ready/served/cancelled/confirmed → 409; món phiên khác → 404; sai token → 404; phiên đóng → 409; audit log)

## Pha 3: User Story 1 - Khách hủy món Chờ xác nhận qua API (Ưu tiên: P1) 🎯 MVP

**Mục tiêu**: API hủy món đúng điều kiện, từ chối từ Đang làm trở đi.
**Tiêu chí kiểm thử độc lập**: `cargo test --test cancel_order_item` qua.

- [X] T003 [US1] Thêm handler `cancel_item` trong `app/be/src/http/handlers/orders.rs`
- [X] T004 [US1] Đăng ký route `POST /customer/sessions/{token}/items/{id}/cancel` trong `app/be/src/routes/api/orders.rs`
- [X] T005 [US1] Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` trong `app/be/`; ghi log vào `.specify/specs/H-08/evidence/`

## Pha 4: User Story 2 - Nút Hủy trên trang "Đơn của bàn" (Ưu tiên: P1)

**Mục tiêu**: Khách bấm Hủy trên món Chờ xác nhận, thấy món chuyển Đã hủy và tổng cập nhật.
**Tiêu chí kiểm thử độc lập**: test `orders-view.spec.ts` qua.

- [X] T006 [P] [US2] Thêm `cancelOrderItem(token, itemId)` vào `app/fe/src/lib/orders.ts`
- [X] T007 [US2] Thêm nút Hủy cho món `pending`, xử lý thành công/lỗi và tải lại trong `app/fe/src/views/customer/OrdersView.vue`
- [X] T008 [US2] Bổ sung test nút Hủy (chỉ hiện với `pending`, gọi API đúng, hiện lỗi 409) trong `app/fe/src/__tests__/orders-view.spec.ts`
- [X] T009 [US2] Chạy `npm run build`, `npm run test:unit`, `npm run lint` trong `app/fe/`; ghi log vào `.specify/specs/H-08/evidence/`

## Pha cuối: Polish & Cross-cutting

- [X] T010 Chụp ảnh màn hình bằng chứng (nếu chạy được `agent-browser`) hoặc ghi rõ lý do; viết `.specify/specs/H-08/evidence/testcases.md`
- [X] T011 Ghi `.specify/specs/H-08/wiki-note.md`

## Sơ đồ phụ thuộc

```text
T001 → T002 → T003 → T004 → T005 → T010 → T011
T001 → T006 → T007 → T008 → T009 → T010 → T011
```

## Chiến lược triển khai

- MVP: User Story 1 (API) rồi User Story 2 (nút FE) — cả hai cùng ưu tiên P1, BE trước để FE gọi API thật.
