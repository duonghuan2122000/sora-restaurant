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

## Liên quan
[[vai-tro-va-quyen]] (Manager đề xuất, Owner duyệt) · [[menu-va-da-chi-nhanh]] · [[mo-hinh-du-lieu]] (`item_approvals`) · [[lo-trinh-trien-khai]] (Làn P, đợt 4 — chưa triển khai)
