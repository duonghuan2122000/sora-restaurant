# Danh sách Task: API "Chờ bưng" + đánh dấu Đã phục vụ

**Mã PBI**: S-10
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 BE: xác nhận cột `order_items.status`, `ready_at`, `served_at` đã có từ H-01 và route nhóm `SERVICE` + `require_branch` trong `app/be/src/routes/web.rs` — không tạo migration mới.

## Pha 2: User Story 1 - Danh sách Chờ bưng + đánh dấu Đã phục vụ (Ưu tiên: P1)

**Mục tiêu**: Nhân viên phục vụ xem được món Sẵn sàng của chi nhánh (cũ trước) và đánh dấu Đã phục vụ; chặn sai trạng thái/phiên/chi nhánh/vai trò.
**Tiêu chí kiểm thử độc lập**: Gọi `GET /branches/{branch}/order-items/ready` và `POST /branches/{branch}/order-items/{id}/serve` với các vai trò, trạng thái món, phiên và chi nhánh khác nhau; kiểm DB `order_items`.

- [X] T002 [US1] BE test: thêm test tích hợp vào `app/be/tests/service_batches.rs` — danh sách Chờ bưng chỉ gồm món `ready` của phiên mở đúng chi nhánh, sắp theo `ready_at` tăng dần; Staff serve món `ready` → 200 + DB `served=served`, `served_at` có giá trị, món biến khỏi danh sách; món `cooking`/`pending`/`served` → 409 `item_not_ready`; phiên đã đóng → 409 `session_closed`; món chi nhánh khác/không tồn tại → 404; kitchen → 403; nhân viên chi nhánh khác → 403; serve lần hai → 409.
- [X] T003 [US1] BE: thêm handler `ready_items` + `serve` trong `app/be/src/http/handlers/service_batches.rs` (transaction + `FOR UPDATE`, kiểm chi nhánh/trạng thái/phiên, cập nhật `order_items`, trả JSON đúng hợp đồng S-11) và đăng ký 2 route `GET /branches/{branch}/order-items/ready`, `POST /branches/{branch}/order-items/{id}/serve` trong nhóm `SERVICE` + `require_branch` ở `app/be/src/routes/web.rs`.

## Pha cuối: Polish & Cross-cutting

- [X] T004 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` trong `app/be`; ghi kết quả vào `.specify/specs/S-10/evidence/test.log` và `.specify/specs/S-10/evidence/testcases.md`; tạo `.specify/specs/S-10/wiki-note.md`.

## Sơ đồ phụ thuộc

- T001 → T002 → T003 (T002 viết test trước, chạy thấy fail rồi mới cài T003) → T004.

## Chiến lược triển khai

- MVP: US1 là toàn bộ phạm vi BE của S-10; một PR duy nhất.
