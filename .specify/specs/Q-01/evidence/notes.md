# Bằng chứng test — Q-01

- `cargo fmt --check`: PASS.
- `cargo clippy --all-targets`: PASS, không warning.
- `cargo test`: toàn bộ test suite PASS (bao gồm 3 test mới trong `tests/price_history.rs`:
  `tao_mon_moi_khong_ghi_lich_su`, `doi_gia_chung_ghi_lich_su_khong_doi_khong_ghi`,
  `gia_rieng_chi_nhanh_dat_moi_doi_va_tro_ve_gia_chung`). Tóm tắt kết quả theo từng file test ở
  `cargo-test-summary.txt` trong cùng thư mục.
