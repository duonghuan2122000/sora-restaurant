# Test case T006 — Kiểm chi nhánh được giao (A-05)

File test: `app/be/tests/branches_access.rs` (MySQL thật, mỗi test một DB riêng). Log: `T006-branches-access-result.log`, toàn bộ: `full-suite-result.log`, clippy: `clippy-result.log`.

| # | Test | Input | Expected | Actual | Kết quả |
|---|------|-------|----------|--------|---------|
| 1 | `staff_chi_nhanh_a_doc_chi_nhanh_b_bi_403` | Staff giao A, GET `/auth/branches/A` rồi `/B` | A: 200 `{id, code:"sora-a"}`; B: 403 `forbidden` "Bạn không được giao chi nhánh này." | Đúng | PASS |
| 2 | `manager_nhieu_chi_nhanh` | Manager giao A, B; đọc A, B, C; `branch_scope` | 200, 200, 403; `Only([A,B])` | Đúng | PASS |
| 3 | `owner_moi_chi_nhanh_va_404_khi_khong_ton_tai` | Owner không có dòng giao; đọc A, B, id không tồn tại | 200, 200, 404 `not_found`; `branch_scope` = `All` | Đúng | PASS |
| 4 | `nguoi_khac_khong_biet_chi_nhanh_co_ton_tai` | Staff; id không tồn tại; id `abc` | 403; 404 | Đúng | PASS |
| 5 | `kitchen_thay_tram_cua_minh` | Kitchen giao A trạm `bar` | 200, `station = "bar"` | Đúng | PASS |
| 6 | `chua_dang_nhap_bi_401` | Không cookie | 401 `unauthenticated` | Đúng | PASS |
| 7 | `khong_duoc_giao_hoac_bi_go_giua_phien_bi_403` | Staff chưa giao → giao → gỡ giao giữa phiên | `Only([])`; 403 → 200 → 403 | Đúng | PASS |
| 8 | Unit `chi_owner_dung_chuoi_moi_la_owner`, `pham_vi_chi_nhanh` (src/http/middleware/branches.rs) | Vai trò lạ, `BranchScope::contains` | Chỉ `owner` là Owner; contains đúng | Đúng | PASS |

Toàn bộ `cargo test`: 17 binary test đều `ok`, 0 failed. `cargo fmt --check` và `cargo clippy --all-targets -- -D warnings` qua.

Ghi chú môi trường: thư mục build dùng chung (`build-dir`) bị các worktree khác ghi đè đồng thời → build riêng bằng `CARGO_BUILD_BUILD_DIR`; DB test riêng `sora_a05_test` để tránh đụng phiên khác.
