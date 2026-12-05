# Test case N-21 (bằng chứng: `T006-cargo-test.log`, `T006-checks.log`)

Chạy: `cargo +stable test` tại `app/be` (MariaDB local, `storage::fake("s3")`). Kết quả: PASS toàn bộ, 8/8 test trong `tests/uploads.rs` + 2 unit test nhận dạng ảnh/key.

| Test | Input | Expected | Actual |
|---|---|---|---|
| chua_dang_nhap_bi_tu_choi | presign/confirm không đăng nhập | 401 | PASS |
| presign_hop_le_tra_url_tai_len | item, image/webp, 5 MB | 200, PUT, expires_in 300, key `uploads/item/*.webp` | PASS |
| presign_tu_choi_sai_loai_qua_co_hoac_sai_muc_dich | gif, pdf, 5MB+1, 0, purpose lạ | 422 kèm `errors.<trường>` | PASS |
| confirm_anh_hop_le_tra_duong_dan | PNG hợp lệ, gọi 2 lần | 200 path/content_type, file còn | PASS |
| confirm_chua_tai_len_tra_404 | key chưa có file | 404 not_found | PASS |
| confirm_noi_dung_sai_bi_xoa | đuôi .png nhưng nội dung GIF | 422, file bị xóa | PASS |
| confirm_qua_5mb_bi_xoa | PNG 5 MB + 1 byte | 422, file bị xóa | PASS |
| confirm_key_sai_mau_bi_tu_choi | `../etc/passwd`, `private/...`, v.v. | 422 | PASS |

`cargo fmt --check` OK, `cargo clippy --all-targets` không cảnh báo. Không chụp ảnh được vì chỉ có output text; log thay thế.

Ghi chú môi trường: toolchain 1.99 không cài được trong sandbox, dùng `cargo +stable` (1.100.1).
