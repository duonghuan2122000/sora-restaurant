# Danh sách Task: API tải ảnh lên và xác nhận ảnh

**Mã PBI**: N-21
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Thêm module route `app/be/src/http/handlers/uploads.rs` (khung), đăng ký route trong `routes/web.rs` (cần session), `handlers/mod.rs`

## Pha 2: User Story 1 - Xin URL tải lên và xác nhận ảnh (Ưu tiên: P1)

**Tiêu chí kiểm thử độc lập**: `cargo test --test uploads` qua.

- [X] T002 [US1] Viết test `app/be/tests/uploads.rs` cho các kịch bản trong plan (TDD)
- [X] T003 [US1] Cài `POST /uploads/presign` (kiểm tra loại, cỡ, sinh key, trả URL tải lên 5 phút)
- [X] T004 [US1] Cài `POST /uploads/confirm` (kiểm tra key, tồn tại, cỡ thực tế, magic bytes, xóa file sai, trả URL)

## Pha cuối: Polish

- [X] T005 Cập nhật `docs/yeu-cau-phi-chuc-nang.md` với hợp đồng API
- [X] T006 Chạy `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test`; lưu bằng chứng vào `.specify/specs/N-21/evidence/`

## Phụ thuộc

T001 → T002 → T003 → T004 → T005, T006.
