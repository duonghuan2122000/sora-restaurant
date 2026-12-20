# Bằng chứng test R-07

| Task | Input | Kết quả mong đợi = thực tế | Đạt |
|---|---|---|---|
| T001/T002 `trung_binh_tung_chang` | 3 món phục vụ (1 thiếu mốc sẵn sàng), món ngoài khoảng / ready / hủy / chi nhánh khác | xác nhận 60s, chế biến 750s (2 dòng), bưng 120s, tổng 740s; khoảng trống → 0 dòng, null | PASS |
| T001/T002 `phan_quyen_va_validate` | manager chi nhánh khác, staff, ngày sai | 403 / 403 / 422 | PASS |
| T003/T004 `service-times-view.spec.ts` | chưa chọn chi nhánh, có dữ liệu, đổi ngày, trống, lỗi API | đúng như mô tả test | PASS |
| T005 màn thật 390px (seed, manager) | `/admin/reports/service-times` | 2 / 11 / 4 / tổng 17 phút, khớp mốc của seeder R-00 (`result.png`) | PASS |

## Tổng kết
- BE: `cargo fmt`, `cargo clippy --all-targets -- -D warnings` sạch; `cargo test --no-fail-fast` (MySQL 8) 416 đạt, 0 lỗi.
- FE: `npm run lint`, `npm run build` sạch; `vitest run` 83 file / 521 test đạt.
- Phát hiện ngoài phạm vi (chưa sửa): `POST /auth/login` không trả `branches`, nên ngay sau đăng nhập người không phải owner thấy "chưa được giao chi nhánh" cho tới khi tải lại trang.
