# Test case N-10: audit_logs + audit::record

Môi trường: MariaDB 10.11 cục bộ, `cargo test` (file `app/be/tests/audit_logs.rs`). Log: `cargo-test-result.log`.

| Test | Input | Expected | Actual |
|---|---|---|---|
| migrate_tao_bang_audit_logs | chạy migration | đủ 9 cột | PASS |
| ghi_va_doc_lai_day_du_before_after | record với user, chi nhánh, entity_id=7, before/after tiếng Việt | đọc lại giống hệt; `at` có giá trị | PASS |
| cho_phep_thieu_before_after_chi_nhanh_va_nguoi_dung | không user/chi nhánh, chỉ after hoặc chỉ before | chấp nhận, cột trống NULL | PASS |
| xoa_nguoi_dung_va_chi_nhanh_van_giu_nhat_ky | xóa user và chi nhánh sau khi ghi | dòng còn, FK = NULL | PASS |
| action_hoac_entity_rong_bi_tu_choi | action rỗng / entity toàn khoảng trắng | lỗi, không ghi | PASS |

Toàn bộ `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`: PASS. Ghi chú: gặp lỗi 1064 do `before` là từ khóa dành riêng, đã sửa bằng backtick.
