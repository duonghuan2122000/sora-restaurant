# Đặc tả tính năng: Sửa lỗi tải logo/ảnh bìa lên Garage

**Mã PBI**: B-11
**Hạng mục lộ trình**: B-11
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Khi chạy hệ thống bằng Docker, Owner chọn logo/ảnh bìa ở `/admin/brand` nhưng ảnh không tải lên được kho lưu trữ và không hiển thị lại. Nguyên nhân: URL tải lên tạm được ký với địa chỉ nội bộ của kho (`garage:3900`) mà trình duyệt không truy cập được; ngoài ra kho chưa cho phép trình duyệt tải lên từ origin khác (CORS) và URL hiển thị ảnh chưa trỏ tới địa chỉ đọc công khai. Hạng mục này sửa để luồng tải ảnh chạy được từ trình duyệt khi triển khai Docker.

## Kịch bản & luồng người dùng

### Luồng chính

1. Owner mở `/admin/brand`, chọn ảnh logo (JPG/PNG/WebP ≤ 5 MB).
2. Hệ thống trả URL tải lên tạm dùng địa chỉ công khai mà trình duyệt truy cập được.
3. Trình duyệt tải ảnh lên kho thành công; hệ thống xác nhận và trả URL hiển thị công khai.
4. Ảnh logo hiện trong khung xem trước và sau khi lưu vẫn hiển thị khi mở lại `/admin/brand`.

### Kịch bản chấp nhận

1. **Given** hệ thống chạy bằng Docker Compose với FE `http://localhost:5173`, **When** Owner chọn logo ở `/admin/brand`, **Then** ảnh được tải lên Garage thành công và hiển thị lại.
2. **Given** địa chỉ nội bộ của kho (`AWS_ENDPOINT`) khác địa chỉ trình duyệt dùng, **When** gọi `POST /uploads/presign`, **Then** URL ký sẵn dùng địa chỉ công khai (`AWS_PUBLIC_ENDPOINT`), không dùng host nội bộ.
3. **Given** ảnh đã tải lên, **When** xác nhận ảnh, **Then** URL trả về dùng gốc `AWS_URL` (địa chỉ đọc công khai) và ảnh mở được bằng trình duyệt.
4. **Given** trình duyệt ở origin FE, **When** gửi `PUT` cross-origin lên bucket, **Then** yêu cầu preflight `OPTIONS` được chấp nhận nhờ CORS của bucket.

### Trường hợp biên

- Không đặt `AWS_PUBLIC_ENDPOINT`: ký URL bằng `AWS_ENDPOINT` (giữ hành vi cũ cho môi trường nội bộ/phát triển).
- `AWS_URL` trống: URL hiển thị dựng từ endpoint như trước.
- Presign/confirm cho mục đích `logo`, `cover`, `item` đều dùng cùng cơ chế.
- Bucket riêng tư `sora-private` (xuất CSV R-08) ngoài phạm vi hạng mục này; ghi nhận xử lý riêng.

## Yêu cầu chức năng

- **FR-001**: URL tải lên tạm do `POST /uploads/presign` trả về PHẢI dùng địa chỉ công khai của kho (`AWS_PUBLIC_ENDPOINT`), không dùng host nội bộ của BE.
- **FR-002**: Việc BE đọc/ghi/xóa file trên kho PHẢI tiếp tục dùng địa chỉ nội bộ (`AWS_ENDPOINT`); hai địa chỉ tách biệt cấu hình.
- **FR-003**: URL hiển thị ảnh trả về từ `POST /uploads/confirm` PHẢI dùng gốc địa chỉ đọc công khai (`AWS_URL`).
- **FR-004**: Bucket ảnh công khai PHẢI cho phép trình duyệt gửi `PUT` cross-origin từ origin FE (CORS) và đọc ảnh công khai qua web endpoint của Garage.
- **FR-005**: Khi không cấu hình `AWS_PUBLIC_ENDPOINT`, hệ thống PHẢI fallback về `AWS_ENDPOINT` để không vỡ môi trường hiện có.
- **FR-006**: Có test tự động khẳng định URL ký sẵn dùng địa chỉ công khai và URL hiển thị dùng `AWS_URL`.

## Tiêu chí thành công

- **SC-001**: Tải logo ở `/admin/brand` lên Garage thành công từ trình duyệt khi chạy Docker Compose và ảnh hiển thị lại ngay sau khi lưu.
- **SC-002**: 100% URL tải lên tạm trả cho trình duyệt chứa host công khai, không chứa host nội bộ `garage`.
- **SC-003**: Tài liệu cấu hình lưu trữ mô tả rõ hai địa chỉ nội bộ/công khai và CORS bucket.
- **SC-004**: Lỗi và kết quả kiểm tra được ghi ở `.specify/specs/B-11/evidence/loi-phat-hien.md`.

## Giả định

- Khi chạy Docker Compose cục bộ: `AWS_PUBLIC_ENDPOINT=http://localhost:3900`, `AWS_URL=http://sora-media.web.garage.localhost:3902`, origin FE `http://localhost:5173`.
- Tên miền `*.localhost` được trình duyệt phân giải về máy cục bộ.
- Bucket `sora-media` là bucket ảnh công khai; bucket riêng tư cho R-08 nằm ngoài phạm vi.

## Ngoài phạm vi

- Bucket riêng tư `sora-private` và URL tải CSV của R-08.
- Thay đổi giao diện màn `/admin/brand` hoặc luồng xử lý ảnh phía FE.
