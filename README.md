# Sora Restaurant

Web thực đơn QR cho chuỗi quán của chính chủ dự án (không phải SaaS). Khách quét QR tại bàn để xem menu và gọi món; nhân viên xác nhận đơn, bếp làm món; chủ chuỗi quản lý menu, giá, chi nhánh và xem doanh thu.

## Giới thiệu

- **Đa chi nhánh, một thương hiệu**: menu chung do Owner quản lý; mỗi chi nhánh ghi đè giá, trạng thái, bật/tắt bán và khung giờ.
- **Vai trò**: `owner`, `manager`, `staff`, `kitchen`; khách không cần đăng nhập.
- **Luồng gọi món**: khách quét QR → gửi đơn → nhân viên xác nhận → bếp làm món → phục vụ. Cập nhật thời gian thực qua Reverb (WebSocket).
- **Không có thanh toán**: không thu tiền, không hóa đơn. Phiên bàn chỉ có `open → closed`.
- Giá luôn được tính lại ở server; tiền là số nguyên VNĐ.

### Công nghệ

| Phần | Thư mục | Công nghệ |
|------|---------|-----------|
| Backend API | `app/be` | Rust, Laravel for Rust 0.1.6, MySQL |
| Frontend | `app/fe` | Vue 3, shadcn-vue, Vite |
| Lưu ảnh | `docker/garage` | Garage (S3-compatible) |

Tài liệu nghiệp vụ nằm ở `docs/`, wiki tổng hợp ở `wiki/`, prototype HTML ở `prototype/`.

## Cách chạy app

### Chạy bằng Docker (khuyến nghị)

Yêu cầu: Docker và Docker Compose. Nếu máy dùng **Kiri** thay Docker Desktop: bật Kiri trước khi chạy, vẫn dùng nguyên các lệnh `docker` / `docker compose` bên dưới (không cần cài Docker Desktop).

1. Tạo file `.env` từ mẫu rồi điền các giá trị bí mật (không commit file này):

   ```bash
   cp .env.example .env
   ```

2. Build và chạy:

   ```bash
   docker compose up --build
   ```

3. Lần đầu, chạy migrate (thêm dữ liệu/tài khoản mẫu cho dev thì dùng `migrate-seed`, lệnh này **xóa sạch DB**):

   ```bash
   docker compose run --rm migrate
   ```

   ```bash
   docker compose run --rm migrate-seed
   ```

4. Truy cập:
   - Frontend: http://localhost:5173
   - Backend API: http://localhost:8000
   - Reverb (WebSocket): `localhost:8080`

### Chạy từng phần khi phát triển

**Backend** (`app/be`, cần Rust theo `rust-toolchain.toml`, MySQL và Garage chạy sẵn):

```bash
cd app/be
cp .env.example .env   # điền APP_KEY, thông tin DB và S3
cargo run
```

Kiểm tra mã: `cargo fmt`, `cargo clippy`, `cargo test`.

**Frontend** (`app/fe`, cần Node.js):

```bash
cd app/fe
cp .env.example .env
npm install
npm run dev
```

Frontend mặc định chạy ở http://localhost:5173 và gọi API ở `VITE_API_URL` (mặc định http://localhost:8000). Đổi `FRONTEND_URL` ở backend nếu frontend chạy ở địa chỉ khác để CORS cho phép.

Lệnh khác: `npm run build`, `npm run test:unit`, `npm run lint`.
