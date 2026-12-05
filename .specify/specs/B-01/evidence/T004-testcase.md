# Test case: B-01 — API đọc/sửa thông tin thương hiệu

Chạy: `cd app/be && cargo test --test brand` (MariaDB 10.11 thật, `.refresh_database()`). Log: `brand-tests-result.log`; toàn bộ: `full-suite-result.log`.

| # | Test | Đầu vào | Kỳ vọng | Thực tế | Kết quả |
|---|------|---------|---------|---------|---------|
| 1 | khach_doc_khi_chua_co_ban_ghi_thay_truong_trong | GET /api/brand, DB chưa có bản ghi | 200, các trường null | đúng | PASS |
| 2 | owner_luu_lan_dau_va_khach_doc_duoc | Owner PUT /brand, rồi khách GET | 200, khách thấy giá trị mới | đúng | PASS |
| 3 | luu_nhieu_lan_van_mot_ban_ghi_va_xoa_logo | Owner PUT 3 lần, logo "  " rồi bỏ trường | 1 bản ghi; logo null | đúng | PASS |
| 4 | vai_tro_khac_owner_bi_403_va_khong_doi_du_lieu | manager/staff/kitchen PUT | 403 `forbidden`, bảng vẫn 0 dòng | đúng | PASS |
| 5 | khach_chua_dang_nhap_sua_bi_401 | PUT không phiên | 401 `unauthenticated` | đúng | PASS |
| 6 | du_lieu_sai_bi_422_va_giu_nguyen_du_lieu_cu | tên rỗng/101 ký tự, màu `red`/`#12345`, URL 501 ký tự | 422 `validation_failed` kèm `errors.<trường>`; dữ liệu cũ giữ | đúng | PASS |

Kiểm tra thêm: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` toàn bộ đều PASS.

Không có ảnh chụp màn hình: hạng mục chỉ có API JSON, bằng chứng là log test.
