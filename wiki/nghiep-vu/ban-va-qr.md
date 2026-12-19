---
title: Quản lý bàn & mã QR
date: 2026-12-06
tags: [nghiep-vu, ban, qr, d-06]
sources: [docs/nghiep-vu.md#5-quản-lý-bàn--mã-qr, .specify/specs/D-06/wiki-note.md, app/be/src/http/handlers/tables.rs]
---

# Quản lý bàn & mã QR

Mỗi bàn có một mã QR cố định in sẵn; đơn gắn đúng bàn nhờ token trong QR, khách không phải chọn bàn.

## Khu vực & bàn
- Theo chi nhánh: khu vực (`areas` — Tầng 1, Sân vườn, Phòng VIP); bàn (`tables`) tạo lẻ hoặc hàng loạt (vd. B01–B20).
- Mỗi bàn: tên, khu vực, số ghế, bật/tắt. Tên bàn chỉ cần không trùng trong cùng chi nhánh.

## Sinh QR
- Mỗi bàn một token ngẫu nhiên **≥ 12 ký tự**, gắn cố định với chi nhánh (`tables.qr_token`, unique).
- Tải PNG/SVG từng bàn hoặc PDF in hàng loạt theo chi nhánh (mẫu standee A6: logo, tên chi nhánh, tên bàn, "Quét để xem menu & gọi món").
- **Đổi QR (thu hồi)**: sinh token mới khi QR bị lạm dụng; token cũ hết hiệu lực ngay — phải in lại QR. API (D-06): `POST /branches/{branch}/tables/{id}/rotate-qr`, Owner/Manager đúng chi nhánh, tái dùng `rules::new_token()` của D-03; phiên bàn (`table_session`) đang mở không bị ảnh hưởng, chỉ lượt quét tiếp theo dùng token mới; ghi nhật ký `table.rotate_qr` (không lưu giá trị token cũ/mới trong nhật ký). Chưa có nút FE tải lại QR (D-07).
- **QR chung của chi nhánh** (tùy chọn, D-09): dán cửa ra vào, chỉ xem menu, không gọi món được. URL `<origin>/m/b/<mã-chi-nhánh>` (QR chỉ chứa mã chi nhánh, không cần token bí mật); trang chỉ xem dùng chung `MenuHeader`/`CategoryBar`/`MenuItemList`, không có giỏ hàng/nút gọi món/gọi nhân viên; lỗi "Quán đang tạm nghỉ" (chi nhánh `paused`/`closed`) / "Mã QR không còn hiệu lực". Nút "Tải QR chi nhánh PNG/SVG" ở `/admin/tables` cạnh "In standee A6", dùng chi nhánh đang chọn (`qr-chi-nhanh.png|svg`). API: `GET /api/customer/branches/{code}/menu`. Chi tiết: [[quet-qr-mo-phien]].

## Sơ đồ bàn trực tiếp (cho Staff)
Lưới bàn theo khu vực, màu theo trạng thái: **Trống · Có khách · Có món chờ xác nhận · Gọi nhân viên**; kèm thời gian ngồi và tổng tiền món đã gọi. Bàn trạng thái Gọi nhân viên nhấp nháy khi còn yêu cầu `pending` (G-03); nhân viên tiếp nhận thì bàn thôi nhấp nháy nhưng vẫn còn trong danh sách đang mở — xem [[goi-nhan-vien]].

## Thao tác trên bàn
- **Mở bàn thủ công**: nhân viên gọi hộ khách không dùng điện thoại (`source = staff` trong `order_batches`).
- **Chuyển bàn**: chuyển toàn bộ phiên sang bàn trống cùng chi nhánh; khách đang mở trang ở bàn cũ được báo và chuyển theo.
- **Gộp bàn**: các phiên gộp thành 1 phiên; QR của các bàn đều vào cùng phiên.
- **Không chuyển/gộp bàn giữa hai chi nhánh.**
- **Đóng bàn**: xem [[xu-ly-don-va-kds]].

## Liên quan
[[luong-khach-goi-mon]] (quét QR → mở/tham gia phiên) · [[quet-qr-mo-phien]] (API F-02) · [[api-khu-vuc]] (API/màn khu vực D-01/D-02) · [[goi-nhan-vien]] (G-01) · [[xu-ly-don-va-kds]] (đóng bàn, mở lại) · [[quy-tac-nghiep-vu]] (BR-04, BR-15) · [[mo-hinh-du-lieu]] (`areas`, `tables`, `table_sessions`) · [[lo-trinh-trien-khai]] (Làn D)
