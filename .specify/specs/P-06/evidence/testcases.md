# Bằng chứng test P-06

## T001 — `khach_chi_thay_va_goi_duoc_mon_rieng_da_duyet`
| Trạng thái món | Mong đợi | Thực tế |
|---|---|---|
| Nháp, Chờ duyệt, Từ chối | 2 menu khách rỗng; gửi đơn 422 `unavailable` | PASS |
| Vừa duyệt (menu rỗng đã cache) | 2 menu có món ngay; gửi đơn 201 | PASS |
| Đã duyệt, chi nhánh khác | menu rỗng; gửi đơn 422 | PASS |

Thử đột biến: tạm bỏ điều kiện `approval_status = 'approved'` trong `effective_menu.rs` → test FAIL (`p06-draft-01: /api/customer/sessions/p06-a/menu`); đã khôi phục.

## Tổng kết
`cargo fmt --check` OK; `cargo clippy --all-targets -- -D warnings` sạch; `cargo test`: 423 passed, 0 failed (MySQL, DB `sora_p06_test`).
Không có ảnh chụp: không đổi giao diện. Chưa thử tay trên trình duyệt.
