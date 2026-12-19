# Đặc tả tính năng: Gắn ảnh vào món

**Mã PBI**: C-08
**Hạng mục lộ trình**: C-08
**Ngày tạo**: 2026-12-19
**Trạng thái**: Đã làm rõ

## Mô tả tổng quan

Owner gắn một ảnh cho món ngay trong form thêm/sửa món trên `/admin/menu/items`: chọn ảnh qua ô tải ảnh dùng chung (N-23), xem trước, tải lên kho, rồi lưu cùng món. Ảnh đã lưu hiện lại khi mở form sửa và hiện cho khách trên thẻ món của menu. Nghiệp vụ: `docs/nghiep-vu.md` mục 4.2 (trường "Ảnh": JPG/PNG/WebP ≤ 5 MB, nén ≤ 300 KB, cắt vuông do quy trình tải ảnh N-21/N-22 lo).

## Kịch bản & luồng người dùng

### Luồng chính

1. Owner mở form "Thêm món" (hoặc "Sửa" một món có sẵn) trên `/admin/menu/items`.
2. Form có ô "Ảnh món"; Owner chọn ảnh JPG/PNG/WebP ≤ 5 MB → thấy xem trước và tiến độ tải lên.
3. Tải lên và xác nhận ảnh xong → ô giữ đường dẫn ảnh vừa tải.
4. Owner bấm "Lưu" → món được lưu kèm đường dẫn ảnh; mở lại form sửa thấy ảnh đã lưu.
5. Owner có thể xóa ảnh hoặc chọn ảnh khác thay thế rồi lưu.
6. Khách xem menu tại bàn thấy ảnh món trên thẻ món.

### Kịch bản chấp nhận

1. **Given** form thêm món **When** tạo món không chọn ảnh và lưu **Then** món được tạo với ảnh trống; mở lại form sửa không có ảnh.
2. **Given** form thêm món **When** chọn ảnh hợp lệ, tải xong rồi lưu **Then** món được tạo kèm đường dẫn ảnh; mở lại form sửa thấy ảnh đó trong ô tải ảnh.
3. **Given** món đã có ảnh **When** Owner xóa ảnh rồi lưu **Then** ảnh của món bị xóa.
4. **Given** món đã có ảnh **When** Owner chọn ảnh khác rồi lưu **Then** ảnh mới thay ảnh cũ.
5. **Given** Owner đang chọn/tải ảnh **When** bấm "Lưu" **Then** món không lưu ảnh dở dang (chờ tải xong mới lưu ảnh) — form vô hiệu hóa ô ảnh trong lúc đang lưu.
6. **Given** tải ảnh lỗi (sai loại, quá 5 MB, lỗi máy chủ, mất mạng) **When** xảy ra **Then** lỗi hiện tiếng Việt ngay tại ô ảnh, các trường khác của form không bị ảnh hưởng; nếu đang sửa món có ảnh cũ thì ảnh cũ được giữ nguyên khi lưu.
7. **Given** Owner gửi đường dẫn ảnh quá dài (> 500 ký tự) hoặc không phải URL `http(s)://` **When** lưu **Then** bị từ chối (client báo dưới ô, máy chủ trả 422 ở trường ảnh).
8. **Given** món có ảnh trong menu **When** khách xem menu **Then** thẻ món hiện ảnh đó.

### Trường hợp biên

- Sửa món chỉ đổi ảnh → các trường khác giữ nguyên; sửa món không gửi trường ảnh → ảnh hiện có giữ nguyên (PUT từng phần).
- Gửi `image_url` rỗng hoặc `null` → xóa ảnh.
- Nhân bản món → món sao chép giữ ảnh của món gốc.
- Lỗi 422 từ máy chủ ở trường `image_url` hiện dưới ô ảnh.
- Tải ảnh lên xong nhưng Owner bấm "Hủy" form → món không đổi ảnh (file trên kho do hạng mục dọn file mồ côi xử lý, ngoài phạm vi).

## Yêu cầu chức năng

- **FR-001**: Form thêm/sửa món PHẢI có ô tải ảnh món dùng component tải ảnh dùng chung (N-23), hiện ảnh đã lưu khi sửa món.
- **FR-002**: Ô ảnh PHẢI cho chọn ảnh, xem trước, hiện tiến độ, báo lỗi và cho xóa/thay ảnh; PHẢI vô hiệu hóa khi form đang lưu.
- **FR-003**: Khi lưu món, PHẢI gửi kèm đường dẫn ảnh đã tải xong (hoặc `null` khi không có ảnh).
- **FR-004**: Máy chủ PHẢI lưu ảnh vào trường `image_url` của món khi tạo, sửa từng phần và nhân bản món; không gửi trường này khi sửa thì giữ nguyên ảnh cũ.
- **FR-005**: Đường dẫn ảnh PHẢI là chuỗi rỗng/null (xóa ảnh) hoặc URL `http://`/`https://` dài tối đa 500 ký tự; sai trả lỗi 422 ở trường ảnh.
- **FR-006**: Danh sách món, xem một món và menu khách PHẢI trả kèm `image_url` của món.
- **FR-007**: Ảnh món đã lưu PHẢI hiện trên thẻ món ở menu khách.

## Tiêu chí thành công

- **SC-001**: Owner gắn được ảnh cho một món mới hoặc món có sẵn trong một lần lưu, không cần rời form.
- **SC-002**: 100% trường hợp ảnh sai loại/quá 5 MB bị chặn tại ô ảnh với thông báo tiếng Việt, không ảnh hưởng các trường khác.
- **SC-003**: Ảnh đã lưu hiện lại đúng khi mở form sửa và hiện trên thẻ món của khách.
- **SC-004**: Món không có ảnh vẫn tạo/sửa bình thường như trước.

## Thực thể chính

- **Món (`menu_items`)**: thêm thuộc tính `image_url` (chuỗi tùy chọn, null = không có ảnh).

## Giả định

- Dùng lại component tải ảnh N-23 (`purpose="item"`) và API tải ảnh N-21/N-22; không viết lại luồng tải/nén/cắt ảnh.
- Lưu đường dẫn công khai (URL) mà N-23 phát ra qua `v-model`, giống cách màn thương hiệu B-02 đang lưu logo/ảnh bìa.
- Danh sách món ở `/admin/menu/items` (C-05) chưa hiện cột ảnh; việc hiển thị ảnh trong danh sách không thuộc phạm vi hạng mục này.

## Ngoài phạm vi

- Nén/cắt ảnh phía máy chủ (N-22), dọn file ảnh mồ côi.
- Hiển thị ảnh trong bảng danh sách món quản trị, ảnh cho món riêng chi nhánh (P-xx) và màn duyệt món.
- Sửa luật hiển thị ảnh trên thẻ món khách (MenuItemCard đã có sẵn phần hiển thị).
