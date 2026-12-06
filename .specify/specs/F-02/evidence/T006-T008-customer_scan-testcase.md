# Test case: `POST /api/customer/scan/{token}` (F-02)

File test: `app/be/tests/customer_scan.rs`. Log chạy: `T006-T008-customer_scan-result.log` (7/7 pass).

| # | Test | Input | Kỳ vọng | Kết quả |
|---|---|---|---|---|
| 1 | `quet_qr_hop_le_tao_phien_moi` | Chi nhánh `active`, bàn `active`, chưa có phiên nào | `201`, `joined=false`, `branch.code="scan-q1"`, `table.name="B01"`, `session.status="open"`; đúng 1 dòng `table_sessions` `open` | PASS |
| 2 | `quet_lai_cung_qr_tham_gia_dung_phien_dang_mo` | Quét lần 2 cùng `qr_token` khi phiên lần 1 vẫn `open` | Lần 2: `200`, `joined=true`, `session.token` giống lần 1; vẫn chỉ 1 dòng `open` | PASS |
| 3 | `ban_co_phien_da_dong_van_tao_phien_moi` | Bàn có 1 phiên `closed` có sẵn, quét QR | `201`, `joined=false`, mã phiên mới khác mã phiên `closed` cũ, đúng 1 dòng `open` | PASS |
| 4 | `ma_qr_khong_ton_tai_tra_loi_rieng` | Token ngẫu nhiên không khớp bàn nào | `404`, `code="invalid_qr_token"` | PASS |
| 5 | `ban_tat_tra_loi_rieng_khong_tao_phien` | Bàn `active=false`, chi nhánh `active` | `409`, `code="table_inactive"`, không tạo dòng `table_sessions` nào | PASS |
| 6 | `chi_nhanh_tam_dong_tra_loi_rieng_khong_tao_phien` | Bàn `active`, chi nhánh `status='paused'` | `409`, `code="branch_unavailable"`, không tạo phiên | PASS |
| 7 | `chi_nhanh_da_dong_han_tra_loi_rieng_khong_tao_phien` | Bàn `active`, chi nhánh `status='closed'` | `409`, `code="branch_unavailable"`, không tạo phiên | PASS |

Kết quả: 7/7 PASS (`cargo test --test customer_scan`). Phủ đủ kịch bản chấp nhận 1, 2, 4, 5, 6, 7, 8 của `spec.md` (kịch bản 3 — hai yêu cầu đồng thời — không có test tải đồng thời riêng; được giảm thiểu bằng `SELECT ... FOR UPDATE` trong transaction, ghi rõ trong `plan.md` mục Rủi ro).
