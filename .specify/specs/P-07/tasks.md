# Tasks: P-07

- [x] T001 Thêm `edit_pending` vào `OwnItem` và tính qua `item_approvals` mới nhất trong `app/be/src/http/handlers/own_items.rs`
- [x] T002 Sửa `update()` để món Đã duyệt lưu đề xuất (INSERT `item_approvals`) thay vì ghi đè `menu_items`, chặn khi đang có đề xuất chờ duyệt — `app/be/src/http/handlers/own_items.rs`
- [x] T003 Sửa `decide()` để duyệt/từ chối đề xuất sửa (áp giá trị khi duyệt, không đổi `approval_status`) — `app/be/src/http/handlers/own_items.rs`
- [x] T004 Thêm `update_status()` + route `PATCH /branches/{branch}/own-items/{id}/status` (không qua duyệt) — `app/be/src/http/handlers/own_items.rs`, `app/be/src/routes/web.rs`
- [x] T005 [P] Sửa test cũ mong đợi 409 khi sửa món đã duyệt; thêm test duyệt/từ chối đề xuất và báo hết không cần duyệt — `app/be/tests/own_items.rs`
- [x] T006 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; lưu log vào `.specify/specs/P-07/evidence/`
- [x] T007 Cập nhật `docs/nghiep-vu.md` mục 4.7 cho khớp cơ chế đề xuất sửa món đã duyệt
