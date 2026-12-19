# wiki-note P-02

- Đã làm: API món riêng chi nhánh `GET|POST /branches/{branch}/own-items`, `PUT .../{id}`, `POST .../{id}/submit` (Owner/Manager chi nhánh được giao).
- Code: `app/be/src/http/handlers/own_items.rs`, `routes/web.rs`, `services/effective_menu.rs`, `services/menu_items.rs`, `tests/own_items.rs`.
- Quy tắc: chỉ sửa/gửi món Nháp hoặc Từ chối (409); menu hiệu lực (menu khách, giỏ, gửi đơn) và báo cáo top món chỉ lấy món riêng `approved`; tên món riêng không trùng món chung/cùng chi nhánh, không chặn tên menu chung.
- Lưu ý P-04: duyệt/từ chối ghi `decision`, `reject_reason` vào bản `item_approvals` mới nhất và cần gọi bump cache menu. P-06: bộ lọc `approved` đã có. P-07: hiện chặn sửa món đã duyệt.
- Trang wiki nên cập nhật: nghiệp vụ menu/đa chi nhánh, prototype/lộ trình làn P.
