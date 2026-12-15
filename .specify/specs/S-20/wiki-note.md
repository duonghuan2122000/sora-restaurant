# S-20 — Job phiên mở quá lâu (BR-11)
- Code: `app/be/src/console/mod.rs` (`stale_sessions`, lịch `hourly`), test `app/be/tests/stale_sessions.rs`.
- Quy tắc: phiên `open` có mốc hoạt động cuối (lớn nhất của `opened_at` và `created_at` các lượt gọi) cách đây > 6 giờ.
  - Không có món chưa hủy → đóng (`closed`, `closed_at`, không `closed_by`), audit `session.auto_close`.
  - Có món → không đóng, audit `session.stale_warning` (tối đa 1 lần / 6 giờ / phiên).
- Không thêm route. Wiki nên cập nhật: nghiệp vụ phiên bàn / BR-11, trang lịch nền (E-12).
