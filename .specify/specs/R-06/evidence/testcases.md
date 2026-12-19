# Bằng chứng test R-06

| Task | Input | Kết quả mong đợi = thực tế | Đạt |
|---|---|---|---|
| T001/T002 `liet_ke_mon_huy_va_tong` | 2 món hủy trong khoảng, 1 ngoài khoảng, 1 đã phục vụ, 1 chi nhánh khác | chỉ 2 dòng, mới nhất trước, tổng 4 phần / 4000; trang 2 rỗng | PASS |
| T002 `phan_quyen_va_validate` | manager chi nhánh khác, staff, ngày/trang sai | 403 / 403 / 422 | PASS |
| T003 `dong_ban_ghi_nguoi_huy` | đóng bàn force còn món chờ | người hủy = người đóng, lý do "Đóng bàn" | PASS |
| T004 `cancellations-view.spec.ts` | chưa chọn chi nhánh, có dữ liệu, đổi ngày ở trang 2, lỗi API | đúng như mô tả test | PASS |
| T005 màn thật (dữ liệu seed, manager) | `/admin/reports/cancellations` | xem `result.png` | PASS |

## Tổng kết
- BE: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` sạch; `cargo test --no-fail-fast` 408 đạt, 2 lỗi.
- 2 lỗi (`customer_branch_menu`, `customer_menu`) do môi trường: chạy trên MariaDB 12.3 (instance tạm), cú pháp upsert bảng `cache` của framework (`AS excluded`) chỉ MySQL 8 hỗ trợ. CI dùng `mysql:8`.
- FE: oxlint, eslint, `npm run build` sạch; `vitest run` 81 file / 515 test đạt.
