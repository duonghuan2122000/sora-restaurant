# Kế hoạch K-05 — Thẻ quá ngưỡng đổi màu

**Mã PBI**: K-05 · **Liên kết spec**: `.specify/specs/K-05/spec.md` · **Ngày tạo**: 2026-12-19

- **BE (nhỏ, bắt buộc để Bếp đọc được ngưỡng)**: B-07 chỉ cho Owner/Manager gọi `GET /branches/{id}/settings` (cấm Bếp — FR-004 B-07). Thêm `kitchen_items::settings` → `GET /branches/{branch}/kitchen/settings` trả `{ kitchen_alert_minutes }`, đặt trong nhóm `require_roles(KITCHEN)` + `require_branch` sẵn có ở `app/be/src/routes/web.rs`. File: `app/be/src/http/handlers/kitchen_items.rs`, `app/be/src/routes/web.rs`, test bổ sung `app/be/tests/kitchen_items.rs`.
- **FE logic** `app/fe/src/lib/kdsCards.ts`: `KITCHEN_ALERT_DEFAULT = 15`; `fetchKitchenAlertMinutes(branchId)` gọi endpoint trên; `isOverdue(since, now, threshold)` = `waitMinutes(since, now) >= threshold`.
- **FE màn hình** `app/fe/src/views/kds/KdsBoardView.vue`: tải ngưỡng cùng danh sách món (lỗi/không có → 15, không chặn thẻ); thẻ quá ngưỡng thêm class `sora-kds-card--alert` (viền/nền đỏ cảnh báo, giờ chờ nổi bật); đổi chi nhánh → tải lại ngưỡng. Không đổi màu chế độ gộp món (K-06).
- **Kiểm thử**: `app/fe/src/__tests__/kds-board.spec.ts` (unit `isOverdue`, view: thẻ 15 phút cảnh báo/14 phút thường, ngưỡng từ cấu hình, fallback 15 khi lỗi); BE test quyền Bếp/Manager/Chủ vs Staff 403 + giá trị đúng.
- **Tài liệu**: `app/fe/CLAUDE.md` (mục Màn KDS), `docs/nghiep-vu.md` dòng B-07 thêm endpoint đọc ngưỡng cho màn bếp.
- **BR/rủi ro**: mục 4.3 (KDS: quá 15 phút đổi màu, ngưỡng cấu hình được); không nới quyền cấu hình B-07; "quá ngưỡng" = `waitMinutes >= ngưỡng`; mặc định 15 khi lỗi.
- **Bằng chứng**: `.specify/specs/K-05/evidence/testcases.md` (+ ảnh giao diện nếu dựng được app).
