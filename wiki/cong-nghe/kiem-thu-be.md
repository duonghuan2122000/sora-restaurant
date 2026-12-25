---
title: Mẫu kiểm thử BE (hồi quy, hiệu năng, concurrency)
date: 2026-12-25
tags: [cong-nghe, test, t-01, t-02, t-04]
sources: [.specify/specs/T-01/, .specify/specs/T-02/, .specify/specs/T-04/, app/be/tests/auth.rs, app/be/tests/revenue_report.rs, app/be/tests/service_batches.rs]
---

# Mẫu kiểm thử BE (hồi quy, hiệu năng, concurrency)

Ba mẫu test bổ sung (làn T, `docs/lo-trinh.md`) ngoài test theo từng endpoint/màn thông thường — dùng khi cần kiểm hành vi không gắn trực tiếp vào một API cụ thể.

## Giả lập hết hạn session (T-01)

Môi trường test dùng `SESSION_DRIVER=memory` (`app/be/src/testing.rs`), không có bảng session trong DB để xóa trực tiếp. Dùng `app.travel(121.minutes())` (`laravel::testing::prelude`, `laravel::time::ToSpan`) để đưa đồng hồ ứng dụng qua khỏi `SESSION_LIFETIME` (mặc định 120 phút) — tương đương hết hạn thật, không cần chờ. Xem `app/be/tests/auth.rs::expired_session_is_rejected`. Đăng xuất do khóa tài khoản giữa phiên (A-09) đã có test riêng từ trước (`deactivating_an_account_ends_its_existing_session`), không trùng mẫu này.

## Đếm query chặn hồi quy N+1 (T-02)

Dùng `db::listen` đăng ký callback đếm câu lệnh SQL, lọc theo tiền tố SQL duy nhất của handler đang kiểm (vì `db::listen` đăng ký toàn cục và `cargo test` chạy song song nhiều test cùng lúc). Seed số dòng dữ liệu tăng dần (vd. 1 rồi 10 chi nhánh), assert số câu lệnh không tăng theo N. Xem `app/be/tests/revenue_report.rs::khong_n_cong_1_khi_tang_so_chi_nhanh`. Phát hiện thật: `chain_revenue` (`GET /reports/revenue/chain`, [[bao-cao]] R-09) từng gọi `revenue_data()` trong vòng lặp theo từng chi nhánh — đã sửa thành 1 câu SQL gộp `GROUP BY ts.branch_id` trong `app/be/src/http/handlers/reports.rs`.

## Test race condition bằng `tokio::join!` (T-04)

Gửi nhiều request đồng thời thật (không giả lập tuần tự) bằng `tokio::join!` gọi thẳng các future của HTTP client test. Xem `app/be/tests/service_batches.rs::hai_nhan_vien_huy_dong_thoi_cung_mon_chi_mot_thanh_cong`: 2 request hủy cùng một `order_item` đang `pending`, assert đúng 1 cái 200, cái còn lại 409 `item_not_cancellable`, dữ liệu cuối chỉ có 1 trạng thái hủy + 1 dòng `audit_logs`. Đã có tiền lệ pattern này ở `branch_item_prices.rs`, `service_request_staff.rs`. Khóa dòng ở phía server dùng `SELECT ... FOR UPDATE` trong transaction (xem `service_batches.rs::cancel`) — test chỉ xác nhận hành vi, không tự tạo cơ chế khóa.

## Không dùng agent-browser cho 3 mẫu trên

Cả 3 đều kiểm ở tầng API/dữ liệu (`cargo test`), không cần trình duyệt. `agent-browser` chỉ bắt buộc cho luồng xuyên nhiều vai trò/màn hình thật (vd. T-03 — xem [[lo-trinh-trien-khai]]), vì cargo test/vitest không xác nhận được render thật qua nhiều tab/vai trò cùng lúc.
