# Test case S-10 — API "Chờ bưng" + đánh dấu Đã phục vụ

**Mã PBI**: S-10
**File test**: `app/be/tests/service_batches.rs` (khối `// --- S-10: ... ---`)

## T002 — Test tích hợp API (viết trước, chạy fail 404 rồi implement)

| # | Test | Input | Expected | Actual | Kết quả |
|---|------|-------|----------|--------|---------|
| 1 | `cho_bung_chi_gom_mon_ready_cua_phien_mo_dung_chi_nhanh_sap_cu_truoc` | 2 món ready (10:05, 10:00) + 1 món cooking ở phiên mở chi nhánh A; 1 món ready chi nhánh B | GET trả 2 món chi nhánh A, món 10:00 trước, đủ `id/session_id/table_name/name/qty/note/ready_at`; đóng phiên → mảng rỗng | Như mong đợi | PASS |
| 2 | `danh_dau_da_phuc_vu_thanh_cong_va_bien_khoi_cho_bung` | Món ready, Staff POST `/order-items/{id}/serve` | 200 `{id, status:"served", served_at}`; DB `served` + `served_at`; món biến khỏi Chờ bưng; serve lần 2 → 409 `item_not_ready` | Như mong đợi | PASS |
| 3 | `chi_danh_dau_duoc_mon_dang_ready` | Món ở `pending`/`cooking`/`served`/`cancelled`, Manager POST serve | 409 `item_not_ready`, trạng thái DB giữ nguyên | Như mong đợi | PASS |
| 4 | `serve_chan_sai_quyen_sai_chi_nhanh_va_phien_dong` | Staff chi nhánh khác / Kitchen gọi cả 2 API; Owner serve món chi nhánh khác; phiên đóng | 403 cho Staff chi nhánh khác và Kitchen; 404 món chi nhánh khác; 409 `session_closed` khi phiên đóng; DB giữ nguyên `ready` | Như mong đợi | PASS |

## T004 — Kiểm tra tự động (log đầy đủ: `evidence/test.log`)

- `cargo fmt --check` → exit 0
- `cargo clippy --all-targets -- -D warnings` → exit 0
- `cargo test` → exit 0; toàn bộ 70 test suite/file passed; `tests/service_batches.rs`: 14 passed, 0 failed (10 cũ + 4 mới S-10)
- Không có thay đổi UI → không chụp `result.png` (BE-only).

## Ghi chú môi trường

- MariaDB local (cổng 3306) dùng plugin `auth_gssapi_client` không tương thích driver sqlx; đã chạy test bằng container MySQL 8 rời `sora-s10-mysql` (cổng 3307, DB `sora_restaurant_test`) qua `.env.testing` cục bộ (không track git).
