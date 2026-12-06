# Test case — D-06: API đổi QR (thu hồi token)

File: `app/be/tests/tables.rs`

## TC1 — `doi_qr_sinh_token_moi_va_ghi_nhat_ky`

- **Input**: Manager thuộc chi nhánh A tạo bàn B01, lấy `qr_token` cũ; gọi `POST /branches/{a}/tables/{id}/rotate-qr`.
- **Expected**: 200, `qr_token` trả về khác token cũ, độ dài ≥ 12; token cũ không còn gắn với bàn nào trong DB (`SELECT ... WHERE qr_token = <cũ>` rỗng); `audit_logs` có đúng 2 dòng cho entity `table`: `table.create`, `table.rotate_qr`.
- **Actual**: Pass (xem `evidence/test-output.txt`, dòng test `tables.rs`).

## TC2 — `doi_qr_khong_cho_chi_nhanh_khac_va_ban_khong_ton_tai`

- **Input**: Owner tạo bàn ở chi nhánh A; Manager chỉ được giao chi nhánh A.
- **Expected/Actual**:
  - Manager gọi rotate-qr qua URL chi nhánh B (không được giao) → 403. Pass.
  - Owner gọi rotate-qr qua URL chi nhánh B cho id bàn thuộc chi nhánh A (không tồn tại trong B) → 404. Pass.
  - Owner gọi rotate-qr với id không tồn tại trong chi nhánh A → 404. Pass.
  - Staff, Kitchen gọi rotate-qr trong chi nhánh được giao → 403 (không đủ quyền quản lý). Pass.

## Kết quả chạy

```
cargo fmt --check        → PASS (không có output)
cargo clippy --all-targets -- -D warnings → PASS
cargo test                → PASS toàn bộ (xem evidence/test-output.txt), bao gồm 8/8 test trong tables.rs
```
