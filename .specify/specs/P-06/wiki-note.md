# P-06: Menu khách chỉ lấy món riêng Đã duyệt
- Bộ lọc đã có từ P-02 ở `app/be/src/services/effective_menu.rs` (nguồn chung của menu khách, cache, giỏ, gửi đơn, thêm món hộ); xóa cache khi duyệt đã có từ P-04.
- P-06 chỉ thêm test đầu-cuối trong `app/be/tests/own_items.rs`; không đổi mã chạy, không đổi nghiệp vụ.
- Lưu ý cho P-07: món đã duyệt đang chờ duyệt lại phải giữ `approved` (bản đề xuất lưu riêng).
- Trang wiki nên cập nhật: page món riêng / duyệt món (nếu có). Lộ trình: đánh ✅ P-06 sau khi merge.
