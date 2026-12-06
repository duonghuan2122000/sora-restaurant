# Đặc tả: Khởi tạo phiên ở FE + trang lỗi QR thân thiện

**Mã PBI**: F-03
**Hạng mục lộ trình**: F-03
**Ngày tạo**: 2026-12-06
**Trạng thái**: Đã duyệt (không còn điểm cần làm rõ)

## Mô tả
Khách quét QR tới `/m/t/{token}`; FE gọi `POST /api/customer/scan/{token}` (hợp đồng F-02), lưu phiên rồi vào `/m`. Lỗi hiện trang thân thiện theo từng mã lỗi (BR-15: chi nhánh xác định theo token).

## Kịch bản chấp nhận
1. Thành công (201/200) → lưu `branch/table/session` vào store + `sessionStorage`, chuyển `/m`, đầu trang hiện "Chi nhánh · Bàn".
2. `invalid_qr_token`, `table_inactive`, `branch_unavailable` → mỗi mã một thông báo tiếng Việt riêng, không chuyển trang.
3. Mất mạng (`network_error`) → thông báo kiểm tra mạng; nút "Thử lại" gọi lại API.
4. Mã lỗi lạ → dùng thông báo của API.

## Yêu cầu
- FR-001 Token được mã hóa URL khi gọi API. FR-002 Không tin thông tin chi nhánh nào ngoài token.
- FR-003 Thông báo ở trang lỗi không lộ chi tiết nội bộ.

## Ngoài phạm vi
Nút tạm nghỉ chi tiết (B-09), QR chỉ xem menu (D-09), menu/giỏ hàng.

## Giả định (tự chọn)
- Đường dẫn QR là `/m/t/:token` (chưa có quy ước trong docs); lưu phiên ở `sessionStorage` (theo tab) để F5 không mất phiên.
