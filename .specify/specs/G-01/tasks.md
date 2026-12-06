# Danh sách Task: Khách gọi nhân viên

**Mã PBI**: G-01
**Nguồn**: plan.md, spec.md

## Định dạng task

`- [x] [MãTask] [P?] [Story?] Mô tả kèm đường dẫn file`

## Pha 1: Setup

- [x] T001 Không cần cài thêm phụ thuộc (`laravel::rate_limit`, `laravel::db` đã sẵn trong `app/be/Cargo.toml`/mã nguồn hiện có) — xác nhận bằng cách đọc `app/be/src/http/handlers/auth.rs` làm mẫu (đã đọc ở bước plan).

## Pha 2: Foundational

- [x] T002 Viết migration `app/be/database/migrations/2026_12_06_000030_create_service_requests_table.rs` tạo bảng `service_requests` (`session_id` FK `table_sessions`, `type`, `note` nullable, `status` default `pending`, `handled_by` FK `users` nullable, `handled_at` nullable, timestamps, index `["session_id","type","status"]`).
- [x] T003 Chạy `cargo run -- migrate` cục bộ để xác nhận migration áp dụng được (ghi log tóm tắt vào `.specify/specs/G-01/evidence/`).

## Pha 3: User Story 1 - Khách tạo yêu cầu gửi nhân viên (Ưu tiên: P1) 🎯 MVP

**Mục tiêu**: Khách gửi được yêu cầu `call_staff`/`need_item`/`other` cho bàn của phiên đang mở, với chặn trùng loại/chống spam/rate limit theo FR-001..FR-006.
**Tiêu chí kiểm thử độc lập**: Gọi `POST /customer/sessions/{token}/service-requests` với token hợp lệ tạo được bản ghi `pending`; các kịch bản từ chối (FR-002..FR-006) trả đúng mã lỗi.

- [x] T004 [US1] Thêm `ApiError`/mã lỗi dùng chung nếu thiếu (`duplicate_request`, `request_cooldown`, `session_closed`, `invalid_session_token`) trong `app/be/src/http/error.rs` hoặc tái dùng hằng có sẵn (`CONFLICT`, `NOT_FOUND`, `TOO_MANY_REQUESTS`) kèm `code` riêng qua `ApiError::abort`.
- [x] T005 [US1] Viết `app/be/src/http/handlers/service_requests.rs`: hàm `create` nhận `Params(token)` + `ValidRequest` body (`type` bắt buộc trong tập hợp lệ, `note` tùy chọn giới hạn độ dài); tra `table_sessions` theo token (404 nếu không có), kiểm `status == "open"` (409 nếu đã đóng).
- [x] T006 [US1] Trong `service_requests::create`: dùng `db::transaction` khóa dòng yêu cầu cùng loại còn mở (`status IN ('pending','acknowledged')`) của `session_id` (`FOR UPDATE`) để chặn trùng (FR-002) và tính chống spam 30 giây dựa trên `created_at` của yêu cầu gần nhất cùng loại (FR-003), theo pattern `open_session_for_update` ở `customer_sessions.rs`.
- [x] T007 [US1] Thêm rate limit chung theo phiên trong `service_requests::create` bằng `laravel::rate_limit::attempt` (tính mọi lượt, kể cả bị chặn trùng/cooldown) với khóa `service-request:{token}` (FR-004).
- [x] T008 [US1] Thêm route `POST /customer/sessions/{token}/service-requests` vào `app/be/src/routes/api/calls.rs`, trỏ tới `service_requests::create`.
- [x] T009 [P] [US1] Viết `app/be/tests/service_requests.rs`: test migration có đủ cột; test tạo thành công (201, status `pending`); test từ chối khi trùng loại đang mở (409 `duplicate_request`); test từ chối trong 30s (429 `request_cooldown`); test loại khác nhau không chặn nhau; test phiên đã đóng (409 `session_closed`); test token không hợp lệ (404); test vượt rate limit (429 `too_many_requests`).
- [x] T010 [US1] Chạy `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test 2>&1 | tail -40`, ghi log tóm tắt + danh sách test case làm bằng chứng vào `.specify/specs/G-01/evidence/test-report.md` (không cần ảnh chụp vì API thuần JSON, dùng log test làm bằng chứng theo đúng tinh thần "chụp ảnh kết quả test").

## Pha 4: Polish & Cross-cutting

- [x] T011 Viết `.specify/specs/G-01/wiki-note.md` (≤ 25 dòng, theo `--batch`): đã làm gì, file code chính, quyết định/quy tắc mới (chặn theo bàn qua session mở, mã lỗi riêng, rate limit theo token phiên), trang wiki nên cập nhật.

## Sơ đồ phụ thuộc

```text
Setup(T001) → Foundational(T002,T003) → US1(T004..T010) → Polish(T011)
```

## Chiến lược triển khai

- **MVP**: chỉ User Story 1 (toàn bộ hạng mục G-01 là một story duy nhất, Giờ=3).
