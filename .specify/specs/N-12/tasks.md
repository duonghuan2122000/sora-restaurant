# Danh sách Task: Quy ước lỗi JSON

**Mã PBI**: N-12
**Nguồn**: plan.md, spec.md, research.md, contracts/error-response.md, quickstart.md

## Pha 1: Setup

- [X] T001 Dựng test hạ tầng: kiểm tra `cargo +stable test --no-run --ignore-rust-version` build được và có MySQL test (theo `app/be/CLAUDE.md`); ghi cách chạy vào `.specify/specs/N-12/evidence/`
- [X] T002 Tạo `app/be/src/http/error.rs` rỗng và khai báo `pub mod error;` trong `app/be/src/http/mod.rs`

## Pha 2: Foundational

- [X] T003 Trong `app/be/src/http/error.rs` định nghĩa bảng mã lỗi chung (`validation_failed`, `unauthenticated`, `forbidden`, `not_found`, `method_not_allowed`, `conflict`, `too_many_requests`, `server_error`) với status + thông báo tiếng Việt mặc định theo `contracts/error-response.md`
- [X] T004 Trong `app/be/src/http/error.rs` định nghĩa kiểu `ApiError` (mã, thông báo, status, `errors` tùy chọn) với `ApiError::new(status, code, message)` và các hàm dựng cho mã chung; cho phép trả từ handler bằng `?`

## Pha 3: User Story 1 - Mọi lỗi API cùng một dạng (Ưu tiên: P1)

**Mục tiêu**: Mọi phản hồi lỗi của route `api` có dạng `{ code, message, errors? }`, thông báo tiếng Việt, không lộ chi tiết nội bộ.
**Tiêu chí kiểm thử độc lập**: các test trong `app/be/tests/errors.rs` qua.

- [X] T005 [US1] Trong `app/be/src/http/error.rs` viết `configure(errors)` dùng `errors.respond`/`errors.render` để chuẩn hóa lỗi do khung sinh (404 route, 405, 401, 403, 422 kèm `errors` theo trường, 429, 5xx ẩn chi tiết) và `ApiError`; đăng ký bằng `.with_errors(...)` trong `app/be/src/app.rs`
- [X] T006 [P] [US1] Tạo `app/be/tests/errors.rs`: test 404 đường dẫn không tồn tại, 405 sai phương thức, 401 `GET /api/auth/me` chưa đăng nhập
- [X] T007 [P] [US1] Trong `app/be/tests/errors.rs` test 422 `POST /api/auth/login` thiếu trường có `errors.<trường>` mảng thông báo và `code = validation_failed`
- [X] T008 [US1] Trong `app/be/tests/errors.rs` test lỗi nghiệp vụ `ApiError` tùy mã (409/403) và lỗi 500 không lộ chi tiết nội bộ (dùng route chỉ có trong test)

## Pha cuối: Polish & Cross-cutting

- [X] T009 Thêm mục "Quy ước lỗi API" (cấu trúc, bảng mã, cách thêm mã mới, quy tắc `.message(...)` tiếng Việt cho validation, ví dụ) vào `docs/yeu-cau-phi-chuc-nang.md`
- [X] T010 Chạy `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test`; lưu log + ảnh/ file kết quả vào `.specify/specs/N-12/evidence/`

## Sơ đồ phụ thuộc

T001 → T002 → T003 → T004 → T005 → (T006, T007 song song) → T008 → T009 → T010. Chỉ một user story.

## Chiến lược triển khai

- MVP: toàn bộ US1 (hạng mục nhỏ, một lát cắt duy nhất).
- Song song: T006 và T007 (cùng file nhưng độc lập, có thể viết trước khi chạy).
