# Đặc tả tính năng: API tải ảnh lên và xác nhận ảnh

**Mã PBI**: N-21
**Hạng mục lộ trình**: N-21
**Ngày tạo**: 2026-12-05
**Trạng thái**: Đã chốt

## Mô tả tổng quan

Người quản lý (Owner/Manager) cần tải ảnh logo, ảnh bìa, ảnh món. Hệ thống cấp một đường dẫn tải lên tạm thời để trình duyệt gửi ảnh thẳng lên kho lưu trữ, sau đó người dùng báo "đã tải xong" để hệ thống kiểm tra ảnh (đúng loại, không quá 5 MB) và trả về đường dẫn ảnh dùng được. File sai loại hoặc quá cỡ bị từ chối và bị xóa. Phạm vi chỉ gồm khâu cấp đường dẫn và xác nhận; nén/cắt ảnh là N-22, giao diện chọn ảnh là N-23.

## Kịch bản & luồng người dùng

### Luồng chính
1. Người dùng đã đăng nhập chọn một ảnh, nói rõ mục đích (logo, ảnh bìa, ảnh món), loại file và dung lượng.
2. Hệ thống kiểm tra sơ bộ loại/dung lượng khai báo, trả về đường dẫn tải lên tạm (hiệu lực 5 phút) cùng định danh ảnh.
3. Trình duyệt tải ảnh lên đường dẫn đó.
4. Người dùng gửi xác nhận kèm định danh ảnh; hệ thống kiểm tra file thực tế rồi trả về đường dẫn công khai của ảnh.

### Kịch bản chấp nhận
1. Ảnh JPG/PNG/WebP ≤ 5 MB: xin đường dẫn thành công; sau khi tải lên, xác nhận trả về đường dẫn ảnh.
2. Khai báo loại không phải JPG/PNG/WebP (ví dụ GIF, PDF): bị từ chối ngay khi xin đường dẫn, có thông báo theo trường.
3. Khai báo dung lượng > 5 MB hoặc ≤ 0: bị từ chối khi xin đường dẫn.
4. Tải lên file thực tế > 5 MB hoặc nội dung không phải ảnh JPG/PNG/WebP (dù khai báo đúng): xác nhận bị từ chối và file bị xóa khỏi kho.
5. Xác nhận khi chưa tải file lên: bị từ chối (không tìm thấy).
6. Chưa đăng nhập: bị từ chối ở cả hai bước.

### Trường hợp biên
- Định danh ảnh sai mẫu hoặc trỏ ra ngoài thư mục tải lên: bị từ chối.
- Xác nhận cùng một ảnh nhiều lần: kết quả như nhau, không lỗi.
- Đường dẫn hết hạn sau 5 phút: tải lên bị kho từ chối.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho người dùng đã đăng nhập xin đường dẫn tải lên tạm cho ảnh với mục đích logo, ảnh bìa hoặc ảnh món.
- **FR-002**: Hệ thống PHẢI chỉ chấp nhận loại JPG, PNG, WebP và dung lượng 1 byte đến 5 MB (5 242 880 byte); khác thì trả lỗi 422 theo từng trường.
- **FR-003**: Đường dẫn tải lên PHẢI có hiệu lực 5 phút, ứng với một định danh ảnh do hệ thống sinh (không do người dùng đặt).
- **FR-004**: Khi xác nhận, hệ thống PHẢI kiểm tra file đã tồn tại, dung lượng thực tế ≤ 5 MB và nội dung thực tế (không tin tên/khai báo) là JPG/PNG/WebP.
- **FR-005**: File không hợp lệ khi xác nhận PHẢI bị xóa khỏi kho và trả lỗi 422; file chưa tải lên trả 404.
- **FR-006**: Xác nhận hợp lệ PHẢI trả đường dẫn lưu và đường dẫn công khai của ảnh.
- **FR-007**: Cả hai thao tác PHẢI yêu cầu đăng nhập (chưa đăng nhập → 401).

## Tiêu chí thành công

- **SC-001**: 100% file sai loại hoặc quá 5 MB bị từ chối, không có đường dẫn ảnh nào được trả cho file đó.
- **SC-002**: Ảnh hợp lệ có đường dẫn công khai ngay sau khi xác nhận.
- **SC-003**: Không file sai nào còn lại trong kho sau khi xác nhận thất bại.

## Thực thể chính

- **Ảnh tải lên**: định danh/đường dẫn lưu, mục đích (logo, ảnh bìa, ảnh món), loại, dung lượng. Chưa có bảng riêng; gắn vào thương hiệu/món ở các hạng mục sau.

## Giả định

- Chưa có phân quyền theo vai trò (làn A chưa làm): tạm chấp nhận mọi người dùng đã đăng nhập; siết Owner/Manager khi có vai trò.
- Nén WebP ≤ 300 KB và cắt vuông thuộc N-22; ở N-21 ảnh giữ nguyên bản gốc đã kiểm tra.
- Không có bảng theo dõi ảnh; định danh chỉ hợp lệ khi đúng mẫu thư mục tải lên.

## Ngoài phạm vi

- Nén/cắt ảnh (N-22), component FE (N-23), gắn ảnh vào món/thương hiệu, dọn file mồ côi.
