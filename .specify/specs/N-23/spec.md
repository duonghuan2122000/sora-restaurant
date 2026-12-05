# Đặc tả tính năng: Component tải ảnh dùng chung

**Mã PBI**: N-23
**Hạng mục lộ trình**: N-23
**Ngày tạo**: 2026-12-05
**Trạng thái**: Đã chốt

## Mô tả tổng quan

Owner/Manager cần một ô tải ảnh dùng lại được ở nhiều màn hình (logo, ảnh bìa, ảnh món): chọn ảnh từ máy, xem trước ngay, theo dõi tiến độ tải lên, thấy lỗi rõ ràng và nhận về đường dẫn ảnh đã tải xong để màn hình chứa nó lưu lại. Phạm vi chỉ gồm thành phần giao diện và luồng tải lên (xin đường dẫn → tải → xác nhận) đã có ở N-21; gắn vào form thương hiệu/món là việc của B-02, C-08.

## Kịch bản & luồng người dùng

### Luồng chính
1. Người dùng bấm vào ô tải ảnh (hoặc kéo thả ảnh vào) và chọn một file ảnh.
2. Ảnh được kiểm tra loại/dung lượng ngay tại máy và hiện bản xem trước.
3. Ảnh được tải lên; thanh tiến độ hiển thị phần trăm.
4. Tải xong, hệ thống xác nhận ảnh; ô hiển thị ảnh đã tải và báo cho màn hình chứa nó đường dẫn ảnh.
5. Người dùng có thể xóa ảnh hoặc chọn ảnh khác thay thế.

### Kịch bản chấp nhận
1. Chọn JPG/PNG/WebP ≤ 5 MB: hiện xem trước, tiến độ chạy đến 100%, rồi báo đã tải xong kèm đường dẫn ảnh.
2. Chọn file sai loại (GIF, PDF...): báo lỗi tiếng Việt ngay, không tải lên.
3. Chọn file > 5 MB: báo lỗi tiếng Việt ngay, không tải lên.
4. Máy chủ từ chối ở bước xin đường dẫn hoặc xác nhận: hiện thông báo lỗi, bỏ xem trước, cho chọn lại.
5. Tải lên thất bại (mất mạng, hết hạn đường dẫn): hiện lỗi, có nút thử lại.
6. Ô đã có ảnh sẵn (ví dụ khi sửa): hiện ảnh hiện có; chọn ảnh mới thì thay thế.
7. Dùng được cho ba mục đích logo, ảnh bìa, ảnh món (khác nhau ở tỷ lệ khung xem trước và nhãn).
8. Thao tác được trên điện thoại (chạm để chọn) và bằng bàn phím.

### Trường hợp biên
- Đang tải mà chọn ảnh khác: hủy lần tải cũ, bắt đầu lần mới.
- Bấm xóa khi đang tải: dừng tải.
- Vô hiệu hóa ô (đang lưu form): không chọn/xóa được.
- Kéo thả nhiều file: chỉ lấy file đầu tiên.

## Yêu cầu chức năng

- **FR-001**: Component PHẢI cho chọn một ảnh bằng bấm chọn file và kéo thả.
- **FR-002**: PHẢI kiểm tra tại máy: chỉ JPG/PNG/WebP, 1 byte đến 5 MB; sai thì báo lỗi tiếng Việt và không gọi máy chủ.
- **FR-003**: PHẢI hiện xem trước ảnh ngay sau khi chọn, trước khi tải xong.
- **FR-004**: PHẢI hiện tiến độ tải lên theo phần trăm.
- **FR-005**: PHẢI thực hiện đủ luồng xin đường dẫn → tải lên → xác nhận và trả cho màn hình chứa đường dẫn lưu và đường dẫn công khai khi thành công.
- **FR-006**: PHẢI hiện lỗi từ máy chủ (kể cả lỗi theo trường) và cho thử lại hoặc chọn ảnh khác.
- **FR-007**: PHẢI cho xóa ảnh/hủy đang tải và thay ảnh; PHẢI hỗ trợ ảnh có sẵn và trạng thái vô hiệu hóa.
- **FR-008**: PHẢI hỗ trợ mục đích logo, ảnh bìa, ảnh món với khung xem trước phù hợp.
- **FR-009**: PHẢI dùng tốt ở ~390px, ~820px, ≥1280px, sáng/tối, thao tác được bằng bàn phím.

## Tiêu chí thành công

- **SC-001**: 100% file sai loại hoặc quá 5 MB bị chặn ngay tại máy với thông báo rõ.
- **SC-002**: Xem trước hiện trong dưới 1 giây sau khi chọn ảnh hợp lệ.
- **SC-003**: Cùng một component dùng được cho cả ba mục đích mà không cần sửa mã bên trong.
- **SC-004**: Người dùng luôn biết trạng thái (đang tải/xong/lỗi) ở mọi thời điểm.

## Thực thể chính

- **Kết quả tải ảnh**: đường dẫn lưu, đường dẫn công khai, mục đích. Component không tự lưu vào thương hiệu/món.

## Giả định

- Dựa vào hai thao tác của N-21 (xin đường dẫn tải, xác nhận); nén/cắt vuông (N-22) làm phía máy chủ, component không xử lý ảnh.
- Mỗi component chỉ một ảnh; phân quyền do màn hình chứa quyết định.
- Giao diện tiếng Việt, một lần chọn một file.

## Ngoài phạm vi

- Gắn vào form thương hiệu (B-02) và món (C-08), cắt ảnh phía trình duyệt, tải nhiều ảnh cùng lúc, dọn file mồ côi.
