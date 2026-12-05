# T006 — Test case N-22

| Test | Input | Expected | Actual |
|---|---|---|---|
| unit `anh_lon_thanh_webp_vuong_duoi_300kb` | JPEG nhiễu 4000x3000 | WebP vuông, ≤ 1200 px, ≤ 300 KB | PASS |
| unit `png_chu_nhat_thanh_vuong_khong_phong_to` | PNG 100x60 | WebP 60x60 | PASS |
| unit `webp_nho_va_vuong_giu_nguyen` | WebP 64x64 | `None` (giữ nguyên) | PASS |
| unit `anh_hong_bi_tu_choi` | byte đầu JPEG + rác | lỗi giải mã | PASS |
| tích hợp `confirm_anh_lon_duoc_nen_webp_vuong` | JPEG 1400x1000 key `.jpg` | key `.webp`, size ≤ 300 KB, gốc bị xóa; confirm lại `.webp` giữ nguyên | PASS |
| tích hợp `confirm_anh_hong_bi_xoa` | PNG đúng byte đầu nhưng hỏng | 422, file bị xóa | PASS |

Log: `T006-cargo-test.log` (fmt, clippy `-D warnings`, `cargo test` toàn bộ qua; test chạy trên MariaDB cục bộ).
