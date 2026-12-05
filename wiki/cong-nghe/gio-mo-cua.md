---
title: Giờ mở cửa chi nhánh
date: 2026-12-05
tags: [cong-nghe, chi-nhanh, b-05, br-07]
sources: [.specify/specs/B-05/spec.md, .specify/specs/B-05/plan.md, .specify/specs/B-05/evidence/T004-T007-testcase.md, app/be/src/services/opening_hours.rs, app/be/tests/opening_hours.rs, docs/nghiep-vu.md]
---

# Giờ mở cửa chi nhánh

Hạng mục B-05 (chỉ logic BE, không route/migration). Hàm thuần trong `services/opening_hours.rs`: `is_open(&BranchSchedule, at)`, `next_open(..)`, `status(..)`. Phục vụ BR-07 ([[quy-tac-nghiep-vu]]): ngoài giờ thì menu chỉ xem, hiện giờ mở tiếp theo ([[luong-khach-goi-mon]]). Dữ liệu ở cột `opening_hours`, `holidays` của bảng `branches` ([[mo-hinh-du-lieu]]); cấu hình sẽ làm ở B-06, màn khách ở F-13, quét QR ở F-02.

- Thời điểm vào là Unix giây UTC; luôn tính theo giờ Việt Nam UTC+7. Không dùng crate ngày giờ (tự tính lịch).
- `opening_hours`: object `mon…sun` → mảng ca `{"open":"HH:MM","close":"HH:MM"}`; `close <= open` là qua nửa đêm (ca thuộc ngày bắt đầu); thiếu khóa = nghỉ cả ngày; NULL/không phải object = mở cả ngày. Khoảng mở `[open, close)`.
- `holidays`: mảng `"YYYY-MM-DD"`, đóng cả ngày (chỉ chặn ca bắt đầu trong ngày đó).
- `status` khác `active` → luôn đóng, không có giờ mở tiếp theo. `next_open` tìm 14 ngày, không có thì `None`.
- Dữ liệu hỏng bị bỏ qua, không lỗi. Test: `tests/opening_hours.rs` (12) + 2 unit test.
