# Yêu cầu phi chức năng — Sora Restaurant

Cập nhật: 05/12/2026 · Đi kèm [tài liệu nghiệp vụ](nghiep-vu.md)

## 1. Công nghệ sử dụng

| Thành phần | Công nghệ | Ghi chú |
| --- | --- | --- |
| Backend | [Laravel for Rust](https://laravel.com/rust/docs/installation) | Framework Rust dựng trên Axum + Tokio: routing, middleware, session, xác thực, validation, queue, notification, broadcasting. Đang **beta**, các bản trước 1.0 có thể thay đổi không tương thích. |
| Cơ sở dữ liệu | MySQL | Bật feature `database-mysql` của `laravel-rust` trong `Cargo.toml` (mặc định framework dùng PostgreSQL). |
| Frontend | Vue 3 tạo bằng `create-vue` + shadcn-vue | Một codebase cho 3 bề mặt: trang khách (menu QR), quản trị, màn hình bếp (KDS). Tailwind CSS theo shadcn. |
| Lưu trữ file | Garage (S3-compatible, tự host) | Ảnh món, logo, ảnh bìa, file QR/PDF in bàn. Truy cập qua API S3. |
| Thời gian thực | Broadcasting của Laravel for Rust | Đẩy đơn mới, trạng thái món, gọi nhân viên, thông báo. Máy chủ WebSocket cụ thể cần chốt khi dựng khung (mục 7). |

## 2. Hiệu năng

- Trang menu khách tải xong dưới 2 giây trên mạng 4G.
- Ảnh món nén WebP ≤ 300 KB, cắt vuông, lazy-load; phục vụ qua CDN hoặc reverse proxy có cache trước Garage.
- Menu khách được cache theo chi nhánh; xóa cache khi menu chung hoặc phần ghi đè của chi nhánh thay đổi.

## 3. Thời gian thực

- Trễ dưới 2 giây từ lúc khách gửi đơn tới lúc nhân viên thấy; tương tự cho trạng thái món và thông báo.
- Kênh theo chi nhánh (đơn, KDS, sơ đồ bàn) và theo phiên bàn (trang khách); mất kết nối thì tự kết nối lại và đồng bộ.

## 4. Giao diện & khả dụng

- Phong cách shadcn, mobile-first; đáp ứng điện thoại (~390 px), iPad (~820 px) và laptop/PC (≥ 1280 px).
- Trang khách: chữ ≥ 14 px, vùng bấm ≥ 44 px, tiếng Việt mặc định; tiếng Anh (tên món nhập 2 ngôn ngữ) ở giai đoạn 2.
- Hỗ trợ giao diện sáng và tối.

## 5. Bảo mật

- HTTPS toàn bộ.
- Token QR ngẫu nhiên ≥ 12 ký tự, không đoán được; đổi QR là thu hồi token cũ ngay.
- Rate limit theo IP và theo bàn cho gửi đơn và gọi nhân viên.
- Phân quyền kiểm tra ở server theo vai trò và chi nhánh được giao; nhân viên không truy cập được dữ liệu chi nhánh khác.
- Mật khẩu băm bằng bcrypt hoặc argon2.
- Nhật ký thao tác sửa giá, hủy món, đóng bàn, duyệt món.
- Bucket Garage không mở công khai ghi; chỉ backend có khóa ghi, ảnh công khai đọc qua đường dẫn chỉ-đọc hoặc URL ký.

## 6. Dữ liệu & vận hành

- Sao lưu MySQL hằng ngày; sao lưu bucket Garage định kỳ.
- Giữ dữ liệu đơn tối thiểu 2 năm.
- Tiền lưu bằng số nguyên VNĐ, không dùng số thực.

## 7. Điểm cần chốt khi dựng khung

- Laravel for Rust đang beta: ghim phiên bản cụ thể và theo dõi thay đổi trước khi nâng cấp.
- Trang tài liệu cài đặt của Laravel for Rust chưa nói tới lưu trữ S3: cần kiểm tra framework có driver S3 sẵn hay dùng thư viện S3 của Rust để nói chuyện với Garage.
- Starter mặc định của Laravel for Rust là Inertia + React; dự án dùng Vue riêng (create-vue), nên cần chọn: frontend tách riêng gọi API, hay Inertia với Vue.
- Máy chủ WebSocket cho broadcasting khi tự host.
