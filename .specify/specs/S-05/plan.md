# Kế hoạch triển khai: API hủy món

**Mã PBI**: S-05
**Liên kết spec**: .specify/specs/S-05/spec.md
**Ngày tạo**: 2026-12-19

## Ngữ cảnh kỹ thuật

- BE Rust — Laravel for Rust 0.1.6 (`app/be`), MySQL; test tích hợp `#[laravel::test]` + `.refresh_database()`.
- Phụ thuộc S-01 (✅, `handlers/service_batches.rs`, nhóm route `SERVICE` + `require_branch`) và N-10 (✅, `audit::record`, bảng `audit_logs`).
- Không có `.specify/memory/constitution.md`; không cần migration mới (`order_items` đã có `cancel_reason`, `cancelled_by`, `cancelled_at`).

## Giai đoạn 0 — Quyết định kỹ thuật

- **Hợp đồng API**: `POST /branches/{branch}/order-items/{id}/cancel`, body `{"reason"?: string|null}` (không có body/`null` = không lý do).
  - 200 `{"id": N, "status": "cancelled", "cancel_reason": "..."|null, "cancelled_by": uid}`.
  - 404 `not_found` (món không thuộc chi nhánh/không tồn tại); 409 `session_closed`; 409 `item_not_cancellable` (Sẵn sàng/Đã phục vụ/Đã hủy).
  - 403 khi món `cooking` mà vai trò không phải owner/manager; 422 `reason` khi `cooking` thiếu lý do hoặc lý do > 500 ký tự / sai kiểu.
  - Route nhóm `SERVICE` (owner/manager/staff) + `require_branch`; kitchen bị 403 ở middleware.
- **Handler**: thêm `cancel` trong `app/be/src/http/handlers/service_batches.rs`; khóa dòng `FOR UPDATE` (join batch + session) trong `db::transaction`, kiểm trạng thái rồi cập nhật `status='cancelled', cancel_reason, cancelled_by, cancelled_at=NOW()` và gọi `audit::record("order_item.cancel", "order_item")` ngay trong transaction (như S-07 `table_sessions::close`).
- **Lý do**: chuẩn hóa trim, rỗng → `None`; bắt buộc khi `cooking`; tối đa 500 ký tự (giống `note` S-03).
- **Phương án khác**: endpoint ở `/order-batches/{id}/cancel` hủy cả lượt — bị loại vì spec chốt hủy từng dòng món và S-06 cần chọn từng món; thêm bảng/bảng mã lý do — bị loại, cột `cancel_reason` đã có và lý do tự do.

## Giai đoạn 1 — Thiết kế

Không tạo file mới ngoài test/bằng chứng: dùng cột sẵn có của `order_items`; `before` ghi `{status, qty, line_total, batch_id}`, `after` ghi `{status: "cancelled", cancel_reason}`.

## Cấu trúc dự án dự kiến

- `app/be/src/http/handlers/service_batches.rs`: handler `cancel`.
- `app/be/src/routes/web.rs`: đăng ký route trong nhóm `SERVICE` + `require_branch`.
- `app/be/tests/service_batches.rs`: test tích hợp hủy món.
- Bằng chứng: `.specify/specs/S-05/evidence/testcases.md`; ghi chú wiki: `.specify/specs/S-05/wiki-note.md`.

## Rủi ro & ngoại lệ có lý do

- Không đụng `docs/` vì nghiệp vụ BR-09/mục 6 đã mô tả đúng hành vi này (chỉ bổ sung chi tiết API vào plan, không đổi quy tắc).
- Không có UI nên không cần `agent-browser`/`result.png`.
