---
title: Mô hình dữ liệu
date: 2026-12-05
tags: [nghiep-vu, du-lieu, schema]
sources: [docs/nghiep-vu.md#8-mô-hình-dữ-liệu]
---

# Mô hình dữ liệu

Hệ thống dùng riêng cho một chuỗi (không SaaS) → **không có cột tenant**; thông tin thương hiệu là một bản ghi cấu hình duy nhất (`brand_settings`). Dữ liệu vận hành gắn `branch_id`; mọi truy vấn của Manager/Staff/Kitchen lọc theo chi nhánh được giao.

**Nguyên tắc chung**: tiền lưu bằng **số nguyên VNĐ** (không số thực). Giá hiệu lực của món tại chi nhánh = `COALESCE(override.price, menu_items.price)`; menu khách được cache theo chi nhánh và xóa cache khi menu chung hoặc ghi đè thay đổi.

## Bảng

| Bảng | Trường chính | Ghi chú |
| --- | --- | --- |
| `brand_settings` | name, logo_url, cover_url, brand_color | 1 bản ghi duy nhất |
| `branches` | id, code, name, address, phone, opening_hours (JSON), holidays (JSON), ordering_enabled, auto_confirm, status | `auto_confirm` mặc định false; status: active / paused / closed |
| `users` | id, name, phone/email, password_hash, role, active | role: owner / manager / staff / kitchen |
| `user_branches` | user_id, branch_id, station | Chi nhánh được giao; station cho vai trò bếp |
| `areas` | id, branch_id, name, name_key, sort | Khu vực; `name_key` unique theo chi nhánh, xóa cứng (D-01, xem [[api-khu-vuc]]) |
| `tables` | id, branch_id, area_id, name, seats, qr_token (unique), active | Đổi QR = sinh token mới |
| `categories` | id, branch_id (null=chung), name, sort, visible, time_from, time_to | |
| `menu_items` | id, branch_id (null=món chung), category_id, name, description, price, compare_price, image_url, tags[], station, status, approval_status, time_from, time_to, sort, deleted_at | status: available/sold_out/hidden; approval_status chỉ cho món riêng: draft/pending/approved/rejected |
| `item_approvals` | id, item_id, proposed (JSON), submitted_by, submitted_at, decision, decided_by, decided_at, reject_reason | Mỗi lần gửi duyệt món riêng hoặc sửa món đã duyệt |
| `branch_item_overrides` | branch_id, item_id, enabled, sold_out, price, time_from, time_to | Null = dùng giá trị chung; `sold_out` (bool) độc lập với `enabled`, thay cho cột `status` cũ (cập nhật theo E-05) |
| `option_groups` | id, name, min_select, max_select | min=1 nghĩa là bắt buộc |
| `options` | id, group_id, name, price_delta, sold_out, sort | |
| `branch_option_overrides` | branch_id, option_id, sold_out | Hết tùy chọn theo chi nhánh |
| `item_option_groups` | item_id, group_id, sort | Nhiều-nhiều; gắn trùng 409, nhóm xóa mềm tự ẩn khỏi món (C-11) |
| `table_sessions` | id, branch_id, table_id, status, opened_at, closed_at, items_total, closed_by | status: open/closed/void |
| `order_batches` | id, session_id, idempotency_key (unique), source, status, note, created_at, confirmed_by | source: guest/staff |
| `order_items` | id, batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, options_snapshot (JSON), note, line_total, status, cancel_reason, cancelled_by | Snapshot để đổi giá/tên không ảnh hưởng đơn cũ |
| `service_requests` | id, session_id, type, note, status, created_at, handled_by | type: call_staff/need_item/other |
| `price_history` | id, item_id, branch_id (null=giá chung), old_price, new_price, changed_by, changed_at | |
| `audit_logs` | id, branch_id, user_id, action, entity, entity_id, before (JSON), after (JSON), at | Hủy món, đóng bàn, sửa menu, sửa giá, duyệt món |

## Quan hệ đáng chú ý
- `menu_items.branch_id` null = món chung (Owner sở hữu); không null = món riêng chi nhánh (cần `approval_status`, xem [[mon-rieng-va-duyet]]).
- Giá hiệu lực: `branch_item_overrides.price` ghi đè `menu_items.price` theo chi nhánh (xem [[menu-va-da-chi-nhanh]]).
- `order_items` lưu **snapshot** tên/giá/tùy chọn tại thời điểm gọi — không bị ảnh hưởng khi menu/giá đổi sau đó.
- `table_sessions` ↔ `tables` ↔ `qr_token`: một token cố định 1 bàn; đổi QR = sinh token mới, không đổi bàn (xem [[ban-va-qr]]).

## Trạng thái triển khai thực tế
Cập nhật 2026-12-05 (N-08): `brand_settings` và `branches` **đã thành migration** (`app/be/database/migrations/2026_12_05_000003_create_brand_settings_table.rs`, `..._000004_create_branches_table.rs`) đúng cột ở bảng trên — chỉ tạo bảng, chưa có API/màn hình (B-01, B-03, B-05 sẽ thêm). Các bảng còn lại của mục 8 vẫn ở dạng thiết kế, chưa thành schema SQL. Xem [[trang-thai-code]] và hạng mục N-09, N-10 trong [[lo-trinh-trien-khai]] (migration `users`/`user_branches`, `audit_logs` là các migration tiếp theo dự kiến).

Cập nhật 2026-12-05 (N-09): `users` được mở rộng (`app/be/database/migrations/2026_12_05_000005_alter_users_add_role_phone_active.rs`): `phone` và `email` nullable + unique, `role` enum owner/manager/staff/kitchen mặc định `staff`, `active` mặc định true; giữ cột `password` và `remember_token` của spike N-01. `user_branches` (`..._000006_create_user_branches_table.rs`): FK cascade tới users và branches, `station` nullable, unique (user_id, branch_id). Quy tắc "có phone hoặc email", "manager ≥ 1 chi nhánh" thuộc tầng nghiệp vụ (A-xx).

Cập nhật 2026-12-06 (C-09): `option_groups`/`options` đã thành migration + API (xem [[nhom-tuy-chon]]); đúng cột ở bảng trên, chưa gắn `branch_id` (đúng thiết kế) và chưa gắn vào món (`item_option_groups`, C-11). F-02: `table_sessions` đã có API tạo/tham gia phiên qua quét QR (xem [[ban-va-qr]]).

Cập nhật 2026-12-06 (H-01): `order_batches` và `order_items` đã thành migration (`..._000040`, `..._000041`) và model; cột mốc thời gian từng trạng thái món nằm trên `order_items`. Trạng thái món lưu chuỗi chữ thường (`pending`, `cooking`, `ready`, `served`, `cancelled`). `order_items.item_id` không cascade (BR-10). Chưa có API (H-02/H-03).

## Liên quan
[[menu-va-da-chi-nhanh]] · [[xu-ly-don-va-kds]] · [[ban-va-qr]] · [[mon-rieng-va-duyet]] · [[vai-tro-va-quyen]] · [[lo-trinh-trien-khai]]

Cập nhật 2026-12-05 (N-10): `audit_logs` đã thành migration (`app/be/database/migrations/2026_12_05_000007_create_audit_logs_table.rs`): `branch_id`/`user_id` nullable, FK `null_on_delete` (giữ lịch sử khi xóa), `entity_id` là chuỗi, `before`/`after` JSON nullable, `at` mặc định thời điểm hiện tại, chỉ mục `(branch_id, at)` và `(entity, entity_id)`. Hàm dùng chung `app::audit::record(AuditEntry::new(action, entity).user(..).branch(..).entity_id(..).before(..).after(..))` trong `app/be/src/audit.rs`. Lưu ý: `before`/`after` là từ khóa dành riêng của MySQL/MariaDB nên SQL tay phải đặt trong dấu backtick.

Cập nhật 2026-12-06 (C-11, E-05): `item_option_groups` đã thành migration + API Owner (xem [[nhom-tuy-chon]]); `branch_item_overrides` có cột `sold_out` (migration `..._000050`), bỏ `status` — docs/nghiep-vu.md mục 8 đã sửa theo E-05.

Cập nhật 2026-12-07 (P-01, Q-01, R-00): `menu_items.approval_status` (default `approved`) và bảng `item_approvals` đã thành migration thật (chỉ migration, chưa API — xem [[mon-rieng-va-duyet]]). Bảng `price_history` đã thành migration + được ghi tự động khi đổi giá chung (C-04) hoặc giá chi nhánh (E-03), kể cả "trở về giá chung"; chưa có API đọc (Q-02). Seeder mẫu đơn hàng (R-00, `app/be/database/seeders/orders.rs`) đã sinh dữ liệu `table_sessions`/`order_batches`/`order_items` nhiều ngày, nhiều chi nhánh để làm nền cho báo cáo.
