# K-05 — Thẻ quá ngưỡng đổi màu (wiki-note)

- Làm: thẻ KDS có thời gian chờ đạt/vượt ngưỡng cảnh báo bếp của chi nhánh thì đổi màu cảnh báo (đỏ); thẻ dưới ngưỡng giữ màu thường; lỗi đọc ngưỡng dùng mặc định 15 phút.
- BE: thêm `GET /branches/{branch}/kitchen/settings` trả `{ kitchen_alert_minutes }` cho nhóm quyền KITCHEN (Owner/Manager/Kitchen, đúng chi nhánh được giao) — chỉ trả ngưỡng, không nới quyền cấu hình của B-07 (`GET/PUT /branches/{id}/settings` vẫn chỉ Owner/Manager).
- FE chính: `app/fe/src/lib/kdsCards.ts` (`KITCHEN_ALERT_DEFAULT = 15`, `fetchKitchenAlertMinutes`, `isOverdue` = `waitMinutes >= ngưỡng`); `app/fe/src/views/kds/KdsBoardView.vue` (tải ngưỡng không chặn thẻ, class `sora-kds-card--alert`); test `app/fe/src/__tests__/kds-board.spec.ts`.
- Quyết định: "quá ngưỡng" hiểu là `waitMinutes >= ngưỡng`; không đổi màu ở chế độ gộp món (K-06); ngưỡng tải lại khi đổi chi nhánh/trạm và theo vòng thăm dò 30 giây.
- Test: BE `app/be/tests/kitchen_items.rs` (2 test mới); FE vitest 499 test qua; ảnh `.specify/specs/K-05/evidence/result.png`.
- Wiki nên cập nhật: trang KDS/xử lý đơn (mục đổi màu thẻ quá ngưỡng), trang API chi nhánh (endpoint ngưỡng cảnh báo cho màn bếp), lộ trình K-05.
