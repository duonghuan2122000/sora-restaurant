# Danh sách Task: B-05 — is_open + giờ mở cửa tiếp theo

**Mã PBI**: B-05
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Tạo module rỗng `app/be/src/services/opening_hours.rs` và khai báo `pub mod opening_hours;` trong `app/be/src/services/mod.rs`

## Pha 2: Foundational

- [X] T002 Trong `app/be/src/services/opening_hours.rs`: hằng múi giờ UTC+7, đổi Unix giây sang (ngày địa phương, phút trong ngày, thứ), đổi ngược; hàm civil-from-days / days-from-civil và định dạng `YYYY-MM-DD`
- [X] T003 Trong cùng file: parse an toàn `opening_hours` (7 khóa mon..sun, ca "HH:MM", bỏ ca lỗi/open==close) và `holidays` (chuỗi YYYY-MM-DD, bỏ phần tử lỗi)

## Pha 3: User Story 1 - Chi nhánh đang mở hay đóng (Ưu tiên: P1)

**Mục tiêu**: `is_open(branch, at)` đúng giờ VN, qua nửa đêm, nhiều ca, ngày nghỉ, trạng thái, chưa cấu hình.
**Tiêu chí kiểm thử độc lập**: kịch bản chấp nhận 1–5, 8–10 của spec.

- [X] T004 [US1] Cài đặt `BranchSchedule` và `is_open` trong `app/be/src/services/opening_hours.rs`
- [X] T005 [US1] Viết `app/be/tests/opening_hours.rs` cho is_open: giờ VN/UTC, ranh giới 08:00/22:00, ca qua nửa đêm, nhiều ca, ngày nghỉ, trạng thái paused/closed, chưa cấu hình, dữ liệu hỏng

## Pha 4: User Story 2 - Giờ mở cửa tiếp theo (Ưu tiên: P1)

**Mục tiêu**: `next_open` và `status`.
**Tiêu chí kiểm thử độc lập**: kịch bản 2, 5, 6, 7, 11.

- [X] T006 [US2] Cài đặt `NextOpen`, `next_open`, `OpenStatus`, `status` (duyệt 14 ngày, bỏ ngày nghỉ) trong `app/be/src/services/opening_hours.rs`
- [X] T007 [US2] Bổ sung test next_open vào `app/be/tests/opening_hours.rs`: cùng ngày, giữa hai ca, Chủ nhật nghỉ, Tết, năm nhuận/chuyển năm, không có ca trong 14 ngày, chi nhánh đóng

## Pha cuối: Polish & Cross-cutting

- [X] T008 Chạy `cargo test` và `cargo clippy`, lưu log vào `.specify/specs/B-05/evidence/`
- [X] T009 Cập nhật `docs/nghiep-vu.md` mục 4.6 (định dạng JSON giờ mở/ngày nghỉ và hàm)

## Sơ đồ phụ thuộc

T001 → T002 → T003 → US1 (T004, T005) → US2 (T006, T007) → T008, T009.

## Chiến lược triển khai

- MVP: US1; sau đó US2. Cả hai nằm trong một file nên không chạy song song.
