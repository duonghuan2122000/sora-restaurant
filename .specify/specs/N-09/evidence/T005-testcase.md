# Test case N-09 (tests/users_and_user_branches.rs)

| Test | Input | Expected | Actual |
|---|---|---|---|
| migrate_tao_du_cot_users_va_user_branches | DB sạch sau migrate | users có phone/role/active; user_branches có user_id/branch_id/station | PASS |
| nguoi_dung_moi_co_mac_dinh_staff_va_active | insert chỉ name/email/password | role=staff, active=true | PASS |
| phone_va_email_duy_nhat_nhung_cho_phep_trong | trùng phone / trùng email; 2 người phone+email NULL | trùng bị từ chối; NULL chấp nhận | PASS |
| role_ngoai_enum_bi_tu_choi | role='admin' | lỗi | PASS |
| phan_cong_chi_nhanh | giao 2 chi nhánh; giao trùng; xóa 1 chi nhánh | 2 ok; trùng lỗi; phân công đi kèm bị xóa | PASS |

Toàn bộ `cargo test`: xem `T008-cargo-test.log` (mọi test qua, gồm auth/broadcast_auth cũ). Migrate + schema thực tế: `T006-rollback-migrate.log`.
Ghi chú: migration của framework là forward-only (không có `migrate:rollback`); chạy lại `migrate` trả "No pending migrations" (idempotent).
