# Ghi chú cho wiki: E-10

- Đã làm: `services::effective_menu::for_branch(branch_id)` trả menu hiệu lực (BE).
- File chính: `app/be/src/services/effective_menu.rs`, `app/be/tests/effective_menu.rs`.
- Quy tắc: giá = COALESCE(override.price, price); loại enabled=0, hidden, xóa mềm, danh mục ẩn/xóa, món riêng chi nhánh khác; `sold_out` = trạng thái chung hoặc ghi đè.
- Chưa lọc khung giờ time_from/time_to; chưa lọc trạng thái duyệt món riêng (chưa có cột).
- Test chưa chạy được do thiếu MySQL; cần chạy lại ở CI.
- Trang wiki nên cập nhật: nghiep-vu (menu hiệu lực), lo-trinh (E-10).
