# Đặc tả tính năng: Giờ mở cửa theo thứ + ngày nghỉ (API và form)

**Mã PBI**: B-06
**Hạng mục lộ trình**: B-06
**Ngày tạo**: 2026-12-05
**Trạng thái**: Đã duyệt (tự chọn các điểm làm rõ, xem Giả định)
**Phạm vi**: BE+FE · 3 giờ · phụ thuộc B-03, B-05

## Mô tả tổng quan

Owner cấu hình cho từng chi nhánh giờ mở cửa theo từng thứ trong tuần (nhiều ca mỗi ngày, ca qua nửa đêm) và danh sách ngày nghỉ (BR-07). Dữ liệu lưu đúng hợp đồng B-05 để `is_open`/`next_open` dùng ngay. Manager xem giờ của chi nhánh mình.

## Yêu cầu chức năng

- **FR-001**: `GET /branches/{id}/hours` (Owner, Manager chi nhánh được giao) trả `opening_hours`, `holidays`, `open`, `next_open`.
- **FR-002**: `PUT /branches/{id}/hours` chỉ Owner; thay cả `opening_hours` (null = chưa cấu hình, mở cả ngày) và `holidays`.
- **FR-003**: Mỗi ca `{open, close}` dạng `HH:MM`, không trùng giờ, tối đa 4 ca/ngày, các ca cùng ngày không chồng nhau; ca `close < open` là qua nửa đêm. Khóa chỉ `mon…sun`; kết quả luôn đủ 7 khóa, ca sắp theo giờ mở.
- **FR-004**: Ngày nghỉ `YYYY-MM-DD` hợp lệ, bỏ trùng, sắp tăng dần, tối đa 400.
- **FR-005**: Sai dữ liệu → 422 tiếng Việt theo khóa (`opening_hours.<thứ>`, `holidays`), dữ liệu cũ giữ nguyên. Vai trò khác 403, chưa đăng nhập 401, chi nhánh không tồn tại 404.
- **FR-006**: Ghi nhật ký `branch.hours.update` (trước → sau).
- **FR-007**: Màn `/admin/branches`: nút "Giờ mở cửa" mỗi chi nhánh mở hộp thoại: bật/tắt cấu hình theo thứ, thêm/xóa ca, thêm/bỏ ngày nghỉ; Manager chỉ xem.

## Kịch bản chấp nhận

1. Owner lưu giờ + ngày nghỉ hợp lệ → đọc lại đúng, đã chuẩn hóa, có nhật ký.
2. Ca sai giờ/trùng/chồng nhau, thứ lạ, ngày nghỉ sai → 422 đúng khóa, không đổi dữ liệu.
3. Manager xem chi nhánh được giao được, chi nhánh khác 403, sửa 403; Staff 403; khách 401.
4. Hộp thoại: lỗi client chặn gửi; lỗi 422 hiện dưới đúng ngày.

## Giả định (tự chọn)

- Chỉ Owner sửa (nhất quán B-03; ít rủi ro nhất); Manager chỉ xem.
- Khóa lỗi phẳng dạng `opening_hours.mon` (khớp bộ lỗi 422 hiện có).
- Không đổi migration/schema: cột JSON đã có từ N-08.
- Thông báo đầu menu, cấu hình đặt món thuộc B-07; tạm đóng thuộc B-08.
