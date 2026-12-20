# Test case P-04

| Task | Input | Kết quả mong đợi / thực tế | Đạt |
|------|-------|----------------------------|-----|
| T001, T003 | Duyệt món còn Nháp / đã Từ chối | 409 | PASS |
| T002 | Manager gọi approve/reject | 403 | PASS |
| T002 | Owner dùng đường chi nhánh khác | 404 | PASS |
| T001 | Từ chối thiếu lý do, lý do trống, 501 ký tự | 422 | PASS |
| T001 | Từ chối có lý do | `rejected`, lý do đã cắt khoảng trắng, không hiện trong menu | PASS |
| T001 | Gửi lại rồi duyệt | `approved`, chỉ hiện ở đúng chi nhánh; bản `item_approvals` cũ giữ kết quả từ chối | PASS |
| T001 | Ghi nhật ký | `own_item.reject`, `own_item.approve` | PASS |

## Log tổng kết (MySQL 8, container `p04-mysql`)

- `cargo test --test own_items`: 3 passed; 0 failed.
- `cargo test`: 414 passed; 0 failed.
- `cargo fmt --check`: đạt. `cargo clippy --all-targets -- -D warnings`: đạt.
