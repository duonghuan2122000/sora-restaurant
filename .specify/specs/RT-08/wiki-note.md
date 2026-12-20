# RT-08 — Kênh `branch.{id}.menu`
- Đã làm: đổi menu/giá/hết món phát `MenuChanged` (public `branch.{id}.menu`); trang `/m/b/{code}` tự tải lại.
- Code: `app/be/src/services/menu_cache.rs` (`bump(Option<i64>)`), `middleware/menu_cache.rs`, `events.rs`, `console/mod.rs`, `app/fe/src/views/customer/BranchMenuView.vue`.
- Quy tắc: mọi đường ghi mới làm đổi menu (vd. duyệt món P-04) phải đi qua `bump_menu_cache` hoặc gọi `menu_cache::bump`.
- Còn thiếu: menu tại bàn, giỏ, xác nhận vẫn dùng `fakeCustomerMenu` nên chưa cập nhật tức thời; cần hạng mục nối API E-11.
- Bẫy: `build-dir` cargo dùng chung giữa các worktree có thể dùng nhầm lib cũ của worktree khác; chạy song song thì đặt `CARGO_BUILD_BUILD_DIR` riêng.
- Trang wiki nên cập nhật: kien-truc-cong-nghe, menu-va-da-chi-nhanh, trang-thai-code.

## Bổ sung 2026-12-21
- Menu tại bàn, giỏ, xác nhận dùng API thật qua `useSessionMenu` (nghe `MenuChanged`); khung giờ (BR-08) FE tự so theo giờ VN.
- Menu trả `option_groups` (thay `variants`/`toppings` giả); giỏ server cũng chặn tùy chọn hết tại chi nhánh.
- Còn giả: giờ mở cửa, thông báo/Wi-Fi ở đầu trang menu (`fakeMenuHeader`), chưa có API.
