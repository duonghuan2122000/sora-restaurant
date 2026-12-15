# Plan K-01
- Thêm `app/be/src/http/handlers/kitchen_items.rs` (`index`), đăng ký trong `handlers/mod.rs`.
- Route trong `app/be/src/routes/web.rs` với `require_roles(KITCHEN)` + `require_branch`.
- Test `app/be/tests/kitchen_items.rs`.
- Không migration: dùng `user_branches.station` (A-08) và `menu_items.station`.
