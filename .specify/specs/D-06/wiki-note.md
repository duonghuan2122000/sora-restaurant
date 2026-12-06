# Wiki note — D-06: API đổi QR (thu hồi token)

- Đã làm: thêm API `POST /branches/{branch}/tables/{id}/rotate-qr` để Owner/Manager (đúng chi nhánh) sinh `qr_token` mới cho một bàn, làm token cũ hết hiệu lực ngay (chỉ đổi cột `qr_token`, không đổi tên/khu vực/trạng thái bàn); ghi nhật ký `table.rotate_qr`.
- File code chính:
  - `app/be/src/http/handlers/tables.rs` — thêm handler `rotate_qr` (tái dùng `rules::new_token()` của D-03, lặp tối đa 3 lần khi trùng unique index).
  - `app/be/src/routes/web.rs` — thêm route trong group `require_roles(MANAGEMENT)` + `require_branch` sẵn có của làn D (không middleware mới).
  - `app/be/tests/tables.rs` — 2 test mới: sinh token mới + ghi nhật ký; từ chối chi nhánh khác/bàn không tồn tại.
- Quyết định/quy tắc mới:
  - Action nhật ký: `table.rotate_qr`, entity `table`; không lưu giá trị token cũ/mới vào `before`/`after` của nhật ký (tránh lưu dữ liệu nhạy cảm dùng để truy cập menu).
  - Phiên bàn (`table_session`) đang mở không bị ảnh hưởng khi đổi QR — chỉ lượt quét QR tiếp theo dùng token mới (giả định ghi trong spec.md, chưa có hạng mục riêng xử lý khác).
  - Không giới hạn số lần đổi QR của một bàn; không đổi hàng loạt (ngoài phạm vi).
- Trang wiki nên cập nhật: `wiki/nghiep-vu/*` phần quản lý bàn & QR (mục tương ứng BR-04, BR-15); `wiki/cong-nghe/*` phần API làn D (bàn/QR) nếu có liệt kê endpoint theo từng hạng mục D-0x.
