# Đặc tả tính năng: Spike lưu file trên Garage

**Mã PBI**: N-02
**Hạng mục lộ trình**: N-02
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Docs đã chốt lưu file trên Garage (kho file tương thích S3, tự host) nhưng tài liệu của framework chưa nêu Garage. Spike này chạy thử thực tế ba khả năng mà các hạng mục sau (tải ảnh món, xuất CSV, in QR) cần, rồi ghi cấu hình đã kiểm chứng vào docs. Người hưởng lợi là đội phát triển: biết chắc Garage dùng được trước khi xây tính năng lên trên.

## Kịch bản & luồng người dùng

### Luồng chính

Nhà phát triển có một Garage chạy thử với hai bucket (công khai và riêng tư). Họ chạy lần lượt ba phép thử và xác nhận từng phép chạy được.

### Kịch bản chấp nhận

1. **Given** bucket công khai và một đường dẫn tải lên tạm được cấp **When** gửi một file ảnh lên đường dẫn đó **Then** file được lưu vào bucket.
2. **Given** một file đã nằm trong bucket công khai **When** mở đường dẫn công khai của file (không cần khóa) **Then** nội dung tải về đúng.
3. **Given** một file trong bucket riêng tư **When** truy cập trực tiếp không có chữ ký **Then** bị từ chối; **When** dùng đường dẫn tạm có hiệu lực 5 phút **Then** tải về đúng nội dung.
4. **Given** đường dẫn tạm đã quá 5 phút **When** truy cập **Then** bị từ chối.

### Trường hợp biên

- Đường dẫn tải lên tạm đã hết hạn thì không tải lên được.
- Bucket riêng tư không thể đọc công khai.
- Cấu hình cho Garage cần khác với MinIO ở điểm nào (kiểu đường dẫn, vùng) phải được ghi lại.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cấp được đường dẫn tải lên tạm để client tải file thẳng lên Garage, và file tải lên đọc lại được đúng nội dung.
- **FR-002**: Hệ thống PHẢI tạo được đường dẫn công khai cho file trong bucket đọc công khai, mở được mà không cần khóa.
- **FR-003**: Hệ thống PHẢI phát được đường dẫn tạm hiệu lực 5 phút cho file trong bucket riêng tư; đường dẫn hết hiệu lực sau thời hạn đó.
- **FR-004**: File trong bucket riêng tư PHẢI không đọc được khi thiếu chữ ký.
- **FR-005**: Cấu hình đã kiểm chứng (biến môi trường, chính sách bucket, lưu ý riêng của Garage) PHẢI được ghi vào docs.

## Tiêu chí thành công

- **SC-001**: Cả ba khả năng (tải lên tạm, đường dẫn công khai, đường dẫn tạm 5 phút) chạy được với Garage, có bằng chứng chạy.
- **SC-002**: Người đọc docs dựng được cấu hình lưu file từ đầu mà không cần thử sai.
- **SC-003**: Đường dẫn tạm bị từ chối sau thời hạn 5 phút trong phép thử.

## Giả định

- Có một Garage chạy thử (cục bộ) để kiểm chứng; nếu môi trường không chạy được Garage thật thì ghi rõ phần chưa kiểm chứng.
- Hai bucket: một công khai đọc, một riêng tư.
- Kết quả chỉ là spike và tài liệu; không xây API nghiệp vụ.

## Ngoài phạm vi

- API cấp URL tải ảnh và kiểm tra loại/kích thước (N-21), nén ảnh WebP.
- Xuất CSV (R-08), CDN/reverse proxy, sao lưu bucket.
