# Kế hoạch triển khai: Nhật ký thao tác (audit log)

**Mã PBI**: N-10
**Liên kết spec**: .specify/specs/N-10/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

Rust 1.99, Laravel for Rust 0.1.6, MySQL; kiểm thử `cargo test` với `.refresh_database()`. Một migration mới + module `src/audit.rs` chứa hàm `audit::record(...)`; không API, không cột tenant.

## Kiểm tra theo hiến pháp dự án

Không có constitution; áp dụng `CLAUDE.md`: không multi-tenant (đạt), dữ liệu vận hành gắn `branch_id` (đạt, nullable cho thao tác cấp thương hiệu), không thanh toán (không liên quan).

## Giai đoạn 0 — Nghiên cứu: xem `research.md`

## Giai đoạn 1 — Thiết kế: `data-model.md`, `quickstart.md` (không có contracts vì không có API)

## Cấu trúc dự án dự kiến

```text
app/be/database/migrations/2026_12_05_000007_create_audit_logs_table.rs  (mới)
app/be/src/audit.rs                                                      (mới: AuditEntry + record)
app/be/src/lib.rs                                                        (thêm pub mod audit)
app/be/tests/audit_logs.rs                                               (mới)
```

## Rủi ro

- Cách bind JSON (`serde_json::Value`) trong `db::query!` chưa xác nhận → thử trực tiếp, nếu không được thì bind chuỗi JSON.
- Môi trường cần MySQL để chạy test.
