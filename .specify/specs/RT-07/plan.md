# Kế hoạch (chế độ gọn) — RT-07
- BE: `events.rs` (`TableSessionClosed`, `TableSessionMoved`, phát `immediately`); `table_sessions.rs` (close, move); `console/mod.rs` (tự đóng); `orders.rs` (thêm thông tin bàn vào `list`).
- FE: `SessionChannel.vue` mới (gắn trong `CustomerLayout.vue`); store `close`/`moveTo`; `OrdersView.vue` không `leaveChannel` nữa.
- Rủi ro: `leaveChannel` ở một trang gỡ luôn listener chung; phiên gộp (bàn khách khác bàn chính).
