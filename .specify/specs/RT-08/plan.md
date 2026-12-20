# Kế hoạch (chế độ gọn) — RT-08
- BE: `events.rs` (`MenuChanged`, public, `immediately`); `services/menu_cache.rs` (`bump(Option<branch_id>)` phát sự kiện); `middleware/menu_cache.rs` (lấy chi nhánh từ đường dẫn); `console/mod.rs` (mở bán lại → bump).
- FE: `views/customer/BranchMenuView.vue` nghe `.MenuChanged`, tải lại ngầm, đồng bộ khi nối lại.
- Rủi ro: trang menu tại bàn chưa nối API (xem spec).
