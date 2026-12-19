# Test case P-02

| Task | Input | Kết quả mong đợi / thực tế | Đạt |
|------|-------|----------------------------|-----|
| T001, T003 | Tạo món riêng (kèm `approval_status=approved`), gửi duyệt | Luôn là `draft` → `pending`; không có trong menu hiệu lực của cả hai chi nhánh | PASS |
| T001 | Đặt `approved` | Chỉ hiện ở chi nhánh của món | PASS |
| T003 | Sửa/gửi lại khi `pending`/`approved` | 409 | PASS |
| T003 | Món `rejected` | Thấy lý do, sửa và gửi lại được | PASS |
| T003 | Manager chi nhánh khác, staff; Owner dùng đường chi nhánh khác | 403; 404; danh sách rỗng | PASS |
| T002 | Trùng tên cùng chi nhánh; Owner tạo món chung cùng tên; gửi duyệt sau đó | 422; 201; 422 | PASS |
| T003 | Ghi nhật ký | 5 dòng `own_item.*` | PASS |

## Log tổng kết (MariaDB 12.3 tạm trên máy local)

- `cargo test --test own_items`: 2 passed; 0 failed.
- `cargo test --no-fail-fast`: 76 suite, 407 passed, 2 failed.
  - `customer_branch_menu::menu_chi_xem_tra_dung_chi_nhanh_va_khong_tao_phien`: 500 do MariaDB không hiểu cú pháp upsert `... as excluded` của cache framework (MySQL 8).
  - `customer_menu::menu_duoc_cache_va_xoa_khi_doi_gia`: 500 cùng đường cache menu.
  - Đây là khác biệt môi trường; cần CI (MySQL 8) xác nhận.
- `cargo clippy --all-targets -- -D warnings`: đạt. `cargo fmt`: đã chạy.
