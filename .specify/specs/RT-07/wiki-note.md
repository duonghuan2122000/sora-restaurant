# Wiki note: RT-07 — Kênh `session.{token}`: đóng bàn, chuyển bàn
- Đã làm: `TableSessionClosed` (đóng bàn, tự đóng BR-11) và `TableSessionMoved {from_table_id, table_id, table_name}` (chuyển bàn), phát tức thời sau commit lên kênh công khai `session.{token}`.
- FE: `components/customer/SessionChannel.vue` gắn ở `CustomerLayout` nên mọi trang khách đều nhận; đóng bàn → "Cảm ơn quý khách"; chuyển bàn → đổi tên bàn + thông báo; đồng bộ khi tải lại/nối lại.
- Quy tắc mới: trang con dùng chung kênh phiên chỉ `stopListening`, không `leaveChannel`. Khách ở bàn đã gộp không bị chuyển theo bàn chính.
- API: `GET /customer/sessions/{token}/orders` thêm `session.table_id|table_name|merged_table_ids`.
- Chưa làm: sự kiện cho gộp bàn, mở lại phiên.
- File chính: `app/be/src/{events.rs,console/mod.rs,http/handlers/table_sessions.rs,http/handlers/orders.rs}`, `app/fe/src/{layouts/CustomerLayout.vue,stores/customerSession.ts}`.
- Trang wiki nên cập nhật: `wiki/cong-nghe/thoi-gian-thuc.md`, `wiki/nghiep-vu/luong-khach-goi-mon.md`.
