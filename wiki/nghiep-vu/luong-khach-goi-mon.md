---
title: Luồng nghiệp vụ của khách (gọi món qua QR)
date: 2026-12-05
tags: [nghiep-vu, khach]
sources: [docs/nghiep-vu.md#3-luồng-nghiệp-vụ-của-khách, prototype/index.html]
---

# Luồng nghiệp vụ của khách

Khách quét QR → vào thẳng menu đúng chi nhánh + đúng bàn → chọn món → gửi đơn → theo dõi → gọi thêm/gọi nhân viên. Không đăng ký, không cài app.

## 1. Quét QR tại bàn
- URL dạng `https://<tên-miền>/m/<mã-chi-nhánh>/<token-bàn>`; token ngẫu nhiên ≥ 12 ký tự, không đoán được (không dùng số bàn trần).
- Kiểm tra: thương hiệu & chi nhánh đang hoạt động, token hợp lệ thuộc đúng chi nhánh, bàn đang bật. Sai → trang lỗi thân thiện "Mã QR không còn hiệu lực, vui lòng gọi nhân viên".
- Bàn chưa có phiên mở → tạo phiên mới; đã có → khách tham gia phiên đó (nhiều người cùng bàn gọi chung — xem [[mo-hinh-du-lieu]] `table_sessions`). API đã làm (F-02): xem [[quet-qr-mo-phien]].
- Ngoài giờ mở cửa: vẫn xem menu, nút gọi món khóa, hiện giờ mở cửa (BR-07, xem [[quy-tac-nghiep-vu]]).

## 2. Xem thực đơn
- Đầu trang: logo thương hiệu, tên chi nhánh, số bàn, giờ mở cửa, ghi chú (Wi-Fi, thông báo).
- Menu = món chung bật tại chi nhánh + món riêng chi nhánh, giá/tình trạng theo chi nhánh (xem [[menu-va-da-chi-nhanh]]).
- Thanh danh mục dính trên cùng, cuộn tới danh mục; tìm theo tên món, **bỏ dấu vẫn tìm được** ("bun bo" → "Bún bò").
- Mỗi món: ảnh, tên, mô tả ngắn, giá, nhãn (Món mới, Bán chạy, Cay, Chay). Hết → mờ + "Tạm hết", không thêm giỏ. Ẩn → không hiện. Ngoài khung giờ bán → hiện "Bán từ 6:00", không gọi được (BR-08).

## 3. Chọn món & tùy chọn
- Mở chi tiết món → chọn biến thể (size, chọn 1 bắt buộc), topping (chọn nhiều, mỗi cái +giá), ghi chú tự do (≤200 ký tự), số lượng.
- Giá dòng = (giá biến thể + tổng giá topping) × số lượng, cập nhật ngay.
- Cùng món + cùng tùy chọn + cùng ghi chú → gộp dòng; khác gì đó → dòng riêng.

## 4. Giỏ hàng
- Lưu trên máy khách theo phiên bàn — mất mạng/tải lại không mất (BR-12).
- Sửa số lượng, xóa dòng, sửa ghi chú; hiện tổng tiền giỏ.
- Giỏ mỗi người riêng; chỉ khi gửi mới gộp vào đơn chung của bàn.

## 5. Gửi đơn (gọi món)
- Bấm "Gửi đơn" → màn xác nhận tóm tắt + tổng → xác nhận.
- **Server kiểm tra lại** từng món theo chi nhánh của bàn: còn bán, đúng khung giờ, giá hiện tại — không tin giá từ máy khách.
- Có món vừa hết/đổi giá → không gửi, báo rõ món nào, khách chỉnh rồi gửi lại (BR-01, BR-02).
- Thành công → tạo 1 "lượt gọi" (`order_batch`) trạng thái Chờ xác nhận, giỏ xóa, nhân viên chi nhánh nhận thông báo real-time.
- Chống gửi trùng bằng **khóa idempotency** (BR-03).

## 6. Theo dõi & gọi thêm
- Trang "Đơn của bàn": mọi lượt gọi trong phiên, trạng thái từng món (Chờ xác nhận / Đang làm / Sẵn sàng / Đã phục vụ / Đã hủy), tổng tiền tham khảo; cập nhật real-time (RT-06: nghe `OrderItemStatusChanged` trên kênh `session.{token}`, cập nhật tại chỗ, xem [[thoi-gian-thuc]]).
- Khách tự hủy món khi còn Chờ xác nhận; từ Đang làm trở đi phải nhờ nhân viên.
- Gọi thêm không giới hạn số lượt tới khi bàn đóng.

## 7. Gọi nhân viên
- Nút nhanh: "Gọi phục vụ", "Xin thêm đá/khăn/chén", "Khác" (ghi chú). Mỗi loại chỉ 1 yêu cầu đang mở/bàn, chống spam 30 giây. API G-01, nút FE "Gọi nhân viên" G-02 và màn xử lý của nhân viên G-03 đã có: xem [[goi-nhan-vien]].

## 8. Kết thúc phiên
- Nhân viên bấm "Đóng bàn" khi khách rời → phiên Đã đóng, không gọi thêm được.
- Trang khách đang mở hiện "Cảm ơn quý khách" (BR-06); quét QR lần sau tạo phiên mới.

## Giới hạn gửi đơn
Tối đa **50 dòng và 99 phần/dòng** mỗi lượt gọi (BR-17); vượt → hỏi lại khách.

## Xem đơn của bàn (H-06)
`GET /api/customer/sessions/{token}/orders`: mọi lượt gọi trong phiên, món kèm snapshot và trạng thái; tổng tham khảo không tính món hủy. Chỉ định danh qua token phiên.

**Tự hủy món Chờ xác nhận (H-08)**: `POST /api/customer/sessions/{token}/items/{id}/cancel` — chỉ khi phiên `open`, lượt gọi `pending` và món `pending`; ghi `cancel_reason = "Khách tự hủy"` + audit, không đổi trạng thái lượt gọi. Từ Đang làm trở đi bị chặn (409 `item_not_cancellable`; 404 `invalid_session_token`/`item_not_found`, 409 `session_closed`). FE: nút **Hủy** cho món Chờ xác nhận ở `/m/orders` (`OrdersView.vue`), tải lại danh sách/tổng sau khi hủy. Chi tiết: [[xu-ly-don-va-kds]].

## Liên quan
[[xu-ly-don-va-kds]] (vòng đời trạng thái món sau khi gửi) · [[ban-va-qr]] (token QR, phiên bàn) · [[quet-qr-mo-phien]] (API quét QR, F-02) · [[goi-nhan-vien]] (API G-01) · [[quy-tac-nghiep-vu]] (BR-01…BR-08, BR-12, BR-17) · [[thoi-gian-thuc]] (kênh `session.{token}`, `branch.{id}.menu`)

## Đóng/chuyển bàn phía khách (2026-12-19)

Đóng bàn → khách thấy "Cảm ơn quý khách"; chuyển bàn → đổi tên bàn + thông báo. Chi tiết: [[thoi-gian-thuc]].
