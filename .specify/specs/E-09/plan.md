# Kế hoạch: E-09 — Khung giờ bán riêng chi nhánh: API + UI

**Mã PBI**: E-09
**Liên kết spec**: `.specify/specs/E-09/spec.md`
**Ngày tạo**: 2026-12-19

## Ngữ cảnh kỹ thuật

- BE: Rust / Laravel for Rust 0.1.6 (MySQL 8), Vue 3 + TypeScript + Vitest.
- Ghi đè theo chi nhánh dùng bảng sẵn có `branch_item_overrides` (unique `branch_id, item_id`).
- Khung giờ món chung lưu ở `menu_items.time_from/time_to` (`HH:MM`, nullable); luật kiểm ở `services::categories::clean_window`; kiểm khung giờ khi gửi đơn ở `services::cart::in_window`; menu khách cache trong `services::menu_cache`.
- API mẫu bám E-03 (`branch_item_prices.rs`) và route nhóm MANAGEMENT + `require_branch` + `bump_menu_cache` trong `routes/web.rs`.

## Quyết định kỹ thuật chính

- Thêm migration cột `time_from`, `time_to` (varchar nullable) vào `branch_item_overrides`; NULL = dùng khung giờ món chung.
- `GET /branches/{branch}/item-hours`: các món đang có khung giờ riêng (kèm `time_from/time_to` chung của món để đối chiếu).
- `PUT /branches/{branch}/item-hours/{item}` body `{ "time_from": "HH:MM", "time_to": "HH:MM" }`: upsert (như E-03 tránh race), kiểm bằng `clean_window`, ghi audit `branch_item.hours`.
- `DELETE /branches/{branch}/item-hours/{item}`: trở về khung giờ chung (đặt cả hai cột NULL), ghi audit khi thực sự xóa (tránh trùng như E-14).
- `effective_menu::for_branch` đổi sang `COALESCE(o.time_from, m.time_from)` / `COALESCE(o.time_to, m.time_to)` → menu khách và `cart` tự áp khung giờ riêng (BR-08); route đã có `bump_menu_cache` nên cache tự xóa.
- FE: thêm `fetchItemHours/setItemHours/resetItemHours/hourMap` vào `lib/branchMenu.ts`; `BranchMenuView.vue` hiện khung giờ hiệu lực, nhãn khung giờ riêng, form nhập `type="time"` hai đầu, nút "Trở về khung giờ chung", kiểm client theo luật `clean_window`.

## Cấu trúc dự kiến

- `app/be/database/migrations/2026_12_19_000002_alter_branch_item_overrides_add_hours.rs`
- `app/be/src/http/handlers/branch_item_hours.rs` (+ khai báo `mod.rs`)
- `app/be/src/routes/web.rs`
- `app/be/src/services/effective_menu.rs`
- `app/be/tests/branch_item_hours.rs`, cập nhật `app/be/tests/effective_menu.rs`
- `app/fe/src/lib/branchMenu.ts`, `app/fe/src/views/admin/BranchMenuView.vue`
- `app/fe/src/__tests__/branch-menu.spec.ts`, `branch-menu-view.spec.ts`
- `docs/nghiep-vu.md` (mục 4.7: hợp đồng API khung giờ riêng chi nhánh)

## Rủi ro & lưu ý

- Món chung có `time_from` khác `time_to`; nếu chỉ ghi đè một đầu sẽ sai — bắt buộc đủ hai đầu như món chung.
- `menu_items` món riêng chi nhánh không dùng ghi đè này (trả 404 như E-03).
- Cache menu khách: route trong nhóm đã bật `bump_menu_cache`, không cần gọi tay.
- Test BE cần MySQL (`service mysql start` nếu chưa chạy, tạo `.env.testing` theo `app/be/CLAUDE.md`).
