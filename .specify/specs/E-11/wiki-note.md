# Ghi chú cho wiki: E-11

- Đã làm: `GET /api/customer/sessions/{token}/menu`, cache menu theo chi nhánh, xóa cache khi đổi menu/ghi đè.
- File chính: `app/be/src/services/menu_cache.rs`, `app/be/src/http/handlers/customer_menu.rs`, `app/be/src/http/middleware/menu_cache.rs`, `app/be/tests/customer_menu.rs`.
- Quy tắc: khóa cache chứa `menu:version`; middleware `bump_menu_cache` tăng version sau mọi ghi thành công ở nhóm route menu/ghi đè (xóa cache mọi chi nhánh). TTL 1 giờ.
- Hợp đồng JSON: `{categories:[{id,name,items:[{id,category_id,name,price,compare_price,station,sold_out}]}]}`; chưa có khung giờ, tùy chọn, ảnh.
- Lưu ý: cache store `database` dùng cú pháp MySQL 8 (`AS excluded`), không chạy trên MariaDB local; test qua local với cache store memory, CI (mysql:8) dùng database.
- Wiki nên cập nhật: nghiep-vu (menu khách), cong-nghe (cache), lo-trinh (E-11).
