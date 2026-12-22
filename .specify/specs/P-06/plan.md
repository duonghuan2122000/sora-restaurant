# Kế hoạch P-06 (chế độ gọn)

- Khảo sát: `services/effective_menu.rs` đã lọc `approval_status = 'approved'` và đúng chi nhánh (từ P-02).
- Menu khách (`menu_cache`) và giỏ/gửi đơn/thêm món hộ (`cart::price_cart`) đều đi qua hàm đó.
- Cache: route approve/reject (P-04) đã gắn `bump_menu_cache`; sửa/gửi duyệt chỉ áp dụng cho món chưa hiện.
- Quyết định: không sửa mã chạy; bổ sung một test đầu-cuối qua HTTP trong `app/be/tests/own_items.rs`.
- Rủi ro: P-07 không được cho món đã duyệt rời trạng thái `approved` khi chờ duyệt lại, nếu không món sẽ biến mất khỏi menu.
