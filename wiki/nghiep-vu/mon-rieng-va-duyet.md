---
title: Món riêng chi nhánh & quy trình duyệt
date: 2026-12-05
tags: [nghiep-vu, menu, da-chi-nhanh, phe-duyet]
sources: [docs/nghiep-vu.md#47-đa-chi-nhánh--cửa-hàng, prototype/index.html]
---

# Món riêng chi nhánh & quy trình duyệt

Manager đề xuất món chỉ bán tại chi nhánh mình (đặc sản địa phương), không hiện ở chi nhánh khác. Món **phải được Owner duyệt** mới lên menu.

## Vòng đời trạng thái (`approval_status`)
```
Nháp (draft) → Chờ duyệt (pending) → Đã duyệt (approved) | Từ chối (rejected, bắt buộc lý do)
```
- Từ chối → Manager sửa rồi gửi lại (quay về pending).
- Owner nhận thông báo khi có món chờ duyệt (qua kênh `user.{id}`, xem [[thoi-gian-thuc]]).
- **Sửa tên/giá/ảnh/mô tả của món đã duyệt cũng phải duyệt lại**: lưu bản đề xuất mới trong `item_approvals`, khách vẫn thấy bản đã duyệt trong lúc chờ.
- **Báo hết/mở bán lại món riêng không cần duyệt** — khác với sửa nội dung món.

## Dữ liệu liên quan
- `menu_items.branch_id` không null = món riêng của chi nhánh đó (menu chung có `branch_id` null).
- `menu_items.approval_status`: draft / pending / approved / rejected.
- `item_approvals`: mỗi lần gửi duyệt món riêng hoặc sửa món đã duyệt — `proposed` (JSON), `submitted_by`, `submitted_at`, `decision`, `decided_by`, `decided_at`, `reject_reason`.
- Quyết định duyệt ghi `audit_logs`.

## Đối chiếu với prototype
`prototype/index.html` có dữ liệu mẫu minh họa đúng luồng này (hàm `seed()`): món `x2` "Bánh xèo miền Tây" ở trạng thái `pending`, món `x4` "Sinh tố bơ" ở trạng thái `rejected` kèm `reason`, món `x5` "Cà phê muối" đã `approved` nhưng có `draft` (đề xuất sửa giá/mô tả chờ duyệt lại) — khớp đúng nghiệp vụ "sửa món đã duyệt phải duyệt lại, khách vẫn thấy bản cũ trong lúc chờ".

## Trạng thái triển khai thực tế
**P-01 xong** (2026-12-07): migration nền — cột `menu_items.approval_status` (mặc định `approved`, không phá món hiện có) và bảng `item_approvals` đã thành schema thật (`app/be/database/migrations/2026_12_07_000001_alter_menu_items_add_approval_status.rs`, `..._000002_create_item_approvals_table.rs`). Chỉ migration, chưa có API/UI (P-02 tiếp theo: Manager tạo/sửa món riêng, gửi duyệt). `decision`/`reject_reason` không ràng buộc ở CSDL — bắt buộc lý do khi từ chối sẽ validate ở tầng ứng dụng (P-04). Xem [[trang-thai-code]].

## Liên quan
[[vai-tro-va-quyen]] (Manager đề xuất, Owner duyệt) · [[menu-va-da-chi-nhanh]] · [[mo-hinh-du-lieu]] (`item_approvals`) · [[lo-trinh-trien-khai]] (Làn P, đợt 4 — P-01 xong, P-02…P-08 chưa triển khai)

## API món riêng của chi nhánh (2026-12-19)

- **P-02** (PR #234, BE): `GET|POST /branches/{branch}/own-items`, `PUT .../{id}`, `POST .../{id}/submit` (Owner/Manager chi nhánh được giao); chỉ sửa/gửi món Nháp hoặc Từ chối (409). Menu hiệu lực (menu khách, giỏ, gửi đơn) và top món chỉ lấy món riêng `approved`. P-04 cần ghi vào bản `item_approvals` mới nhất và xóa cache menu.

## Duyệt / từ chối

- **P-04** (PR #238, BE): `POST /branches/{branch}/own-items/{id}/approve|reject` (chỉ Owner, chỉ món Chờ duyệt, sai trạng thái 409 `item_not_pending`); lý do từ chối bắt buộc ≤ 500 ký tự; duyệt kiểm lại luật món; ghi bản `item_approvals` mới nhất, audit, xóa cache menu. Chưa có API hàng chờ toàn chuỗi (P-05); `approve` chưa áp `proposed` cho bản sửa món đã duyệt (P-07).

## Cập nhật 2026-12-22

- **P-03** (PR #248, FE): `/admin/menu/own-items` (Owner, Manager): danh sách, trạng thái, lý do từ chối, tạo/sửa món Nháp hoặc Từ chối, gửi duyệt; chưa có xóa. `GET /menu/categories` mở cho Manager (chỉ đọc). Tồn đọng: `GET /menu/items` vẫn chỉ Owner, màn Menu chi nhánh có thể lỗi 403 với Manager (cần kiểm).
- **P-06** (PR #247, test): menu khách, giỏ, gửi đơn đã lọc món riêng `approved` đúng chi nhánh từ P-02 (`services/effective_menu.rs`). Lưu ý P-07: món đã duyệt chờ duyệt lại phải giữ `approved`, bản đề xuất lưu riêng.

## Cập nhật 2026-12-24 — P-08

- **P-08** (PR #254, BE+FE): gửi duyệt (P-02) phát `OwnItemPending` tới mọi `role = 'owner'` trên kênh `user.{id}`; duyệt/từ chối (P-04) phát `OwnItemDecided` tới đúng người `submitted_by` của lần gửi duyệt gần nhất, kèm lý do nếu từ chối. FE: toast `OwnItemNotifications.vue` gắn ở `AdminLayout`, tự ẩn 8 giây, không lưu lịch sử.

## Cập nhật 2026-12-25 — P-07

- **P-07** (PR #256, BE): món riêng chi nhánh đang Đã duyệt khi bị sửa tên/giá/ảnh/mô tả/nhãn/trạm/khung giờ → lưu thành đề xuất chờ Owner duyệt lại (tái dùng bảng `item_approvals`, không thêm cột mới: dòng mới nhất `decision IS NULL` khi `approval_status = 'approved'` là đang có đề xuất `edit_pending`); món giữ `approved` suốt quá trình nên khách không mất món khỏi menu. Owner duyệt mới áp giá trị đề xuất; từ chối thì giữ nguyên bản cũ. Báo hết/mở bán lại tách route riêng (`PATCH .../own-items/{id}/status`), luôn áp ngay không cần duyệt. Đang có đề xuất chờ duyệt thì chặn gửi thêm (409 `edit_pending`).
