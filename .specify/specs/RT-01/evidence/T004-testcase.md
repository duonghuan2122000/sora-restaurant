# Test case: RT-01 — Ủy quyền kênh `branch.{id}.service`, `branch.{id}.kitchen`

File: `app/be/tests/channels_realtime.rs` · Chạy: `cargo test --test channels_realtime`
Log đầy đủ: `cargo-test-channels_realtime.log` (9/9 passed); log cả bộ: `cargo-test-full.log`.

| # | Test | Input (vai trò, chi nhánh được giao, kênh xin nghe) | Kỳ vọng | Kết quả |
|---|------|------------------------------------------------------|---------|---------|
| 1 | `staff_nghe_duoc_kenh_service_chi_nhanh_duoc_giao` | Staff, giao `A`, xin `branch.A.service` | 200 (được phép) | PASS |
| 2 | `staff_bi_tu_choi_kenh_service_chi_nhanh_khac` | Staff, giao `A`, xin `branch.B.service` | 403 (từ chối) | PASS |
| 3 | `kitchen_nghe_duoc_kenh_kitchen_chi_nhanh_duoc_giao` | Kitchen, giao `A`, xin `branch.A.kitchen` | 200 | PASS |
| 4 | `staff_bi_tu_choi_kenh_kitchen` | Staff, giao `A`, xin `branch.A.kitchen` (sai loại kênh) | 403 | PASS |
| 5 | `kitchen_bi_tu_choi_kenh_service` | Kitchen, giao `A`, xin `branch.A.service` (sai loại kênh) | 403 | PASS |
| 6 | `owner_va_manager_nghe_duoc_ca_hai_kenh_chi_nhanh_quan_ly` | Owner (mọi chi nhánh) và Manager giao `A`, xin cả `branch.A.service` và `branch.A.kitchen` | 200 cho cả 4 yêu cầu | PASS |
| 7 | `manager_bi_tu_choi_chi_nhanh_khong_duoc_giao` | Manager, giao `A` (không có `B`), xin `branch.B.service` | 403 | PASS |
| 8 | `chua_dang_nhap_bi_tu_choi` | Chưa đăng nhập, xin `branch.A.service` và `branch.A.kitchen` | 403 cho cả hai | PASS |
| 9 | `chi_nhanh_khong_ton_tai_bi_tu_choi` | Staff đã đăng nhập, xin `branch.999999.service` (chi nhánh không tồn tại) | 403 | PASS |

Bao phủ đủ 9 kịch bản chấp nhận trong `spec.md` (mục Kịch bản chấp nhận 1–9) và trường hợp biên "sai vai trò"/"sai chi nhánh" nêu trong tiêu chí xong của dòng lộ trình RT-01.

## Lưu ý vận hành phát hiện trong quá trình làm (không thuộc phạm vi sửa)

Lúc đầu, hàm ủy quyền map mọi lỗi từ `branch_access` (kể cả lỗi kỹ thuật DB tạm thời khi chạy `cargo test` với tải cao — nhiều test binary chạy đồng thời) thành "bị từ chối" (`Ok(false)`), khiến test thỉnh thoảng fail giả (flaky) dưới tải cao của `cargo test` toàn bộ (không xảy ra khi chạy riêng `cargo test --test channels_realtime`). Đã sửa: chỉ coi đúng lỗi 403/404 từ `branch_access` là bị từ chối, lỗi kỹ thuật khác lan ra ngoài (không nuốt âm thầm) — xem `app/be/src/routes/channels.rs`, hàm `authorize_branch_channel`.
