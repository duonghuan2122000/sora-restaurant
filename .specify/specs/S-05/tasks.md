# Danh sách Task: API hủy món

**Mã PBI**: S-05
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 BE: xác nhận cột `order_items.cancel_reason`, `cancelled_by`, `cancelled_at` đã có (H-01) và `audit::record` (N-10) dùng được — không tạo migration mới.

## Pha 2: User Story 1 - Hủy món Chờ xác nhận hoặc Đang làm (Ưu tiên: P1)

**Mục tiêu**: Nhân viên hủy được món Chờ xác nhận; Manager/Owner hủy được món Đang làm kèm lý do bắt buộc; ghi nhật ký, chặn sai quyền/chi nhánh/trạng thái.
**Tiêu chí kiểm thử độc lập**: Gọi `POST /branches/{branch}/order-items/{id}/cancel` với các vai trò, trạng thái món và lý do khác nhau; kiểm DB `order_items` và `audit_logs`.

- [X] T002 [US1] BE test: thêm test tích hợp vào `app/be/tests/service_batches.rs` — Staff hủy món `pending` không lý do → 200 + DB `cancelled_by/cancelled_at/cancel_reason`, có audit `order_item.cancel`; Manager/Owner hủy món `cooking` kèm lý do → 200 + lưu lý do; Manager hủy `cooking` thiếu/toàn khoảng trắng lý do → 422 `errors.reason`; Staff hủy `cooking` → 403; món `ready`/`served`/`cancelled` → 409 `item_not_cancellable`; phiên đã đóng → 409 `session_closed`; món chi nhánh khác → 404; kitchen → 403; lý do > 500 ký tự → 422; hủy lần hai → 409.
- [X] T003 [US1] BE: thêm handler `cancel` trong `app/be/src/http/handlers/service_batches.rs` (validate reason, `FOR UPDATE` trong `db::transaction`, kiểm trạng thái/phiên quyền theo vai trò, cập nhật `order_items`, gọi `audit::record` trong transaction, trả JSON kết quả) và đăng ký route `POST /branches/{branch}/order-items/{id}/cancel` trong nhóm `SERVICE` + `require_branch` ở `app/be/src/routes/web.rs`.

## Pha cuối: Polish & Cross-cutting

- [X] T004 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` trong `app/be`; ghi kết quả và test case vào `.specify/specs/S-05/evidence/testcases.md`; tạo `.specify/specs/S-05/wiki-note.md`.

## Sơ đồ phụ thuộc

- T001 → T002 → T003 (T002 viết test trước, chạy thấy fail rồi mới cài T003) → T004.

## Chiến lược triển khai

- MVP: US1 là toàn bộ phạm vi BE của S-05; một PR duy nhất.
