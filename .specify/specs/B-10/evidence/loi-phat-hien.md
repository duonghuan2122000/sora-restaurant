# Lỗi phát hiện khi chụp bằng chứng màn Thương hiệu trên backend thật (B-10)

Ngày 2026-12-19; môi trường: MariaDB 12.3.2 (cổng 3307, datadir tạm) + BE `sora-restaurant-be` cổng 8000 (code worktree hiện tại) + S3 tương thích tối giản cục bộ cổng 3900 (thay Garage vì Docker daemon không chạy) + FE Vite 5173, trình duyệt `agent-browser`/Chrome headless.

## L1 (BE, mức trung bình — B-01/N-12): lỗi 422 của `PUT /brand` trả tiếng Anh cho luật chung

- **Tái hiện** (phiên Owner, `PUT http://localhost:8000/brand`):
  - `{"name":"","logo_url":"","cover_url":"","brand_color":""}` → `422 errors.name = ["The name field is required."]`
  - `name` dài 101 ký tự → `422 errors.name = ["The name field must not be greater than 100 characters."]`
  - `logo_url` dài 501 ký tự → `422 errors.logo_url = ["The logo url field must not be greater than 500 characters."]`
  - `brand_color: "xanh"` (tên hợp lệ) → `422 errors.brand_color = ["Màu chủ đạo phải có dạng #RRGGBB."]` (tiếng Việt, đúng).
- **Nguyên nhân**: các luật khai báo bằng `#[validate(required, max_length(...))]` trong `app/be/src/http/handlers/brand.rs` dùng thông báo mặc định tiếng Anh của `laravel-rust`; chỉ luật màu có thông báo tiếng Việt tự viết.
- **Ảnh hưởng**: `BrandView.vue` hiển thị nguyên văn `errors` từ máy chủ dưới ô (`useFormErrors`), nên khi lỗi do máy chủ trả (bỏ qua kiểm tra client, gọi API, dữ liệu cũ/race) người dùng thấy tiếng Anh — lệch B-02 FR-005 và quy ước N-12 (thông báo tiếng Việt).
- **Hướng sửa gợi ý**: đặt thông báo tiếng Việt cho các luật trong `brand.rs` (vd. kiểm tra thủ công như `brand_color` hoặc cơ chế message của framework), giữ đúng câu chữ phía FE: "Vui lòng nhập tên thương hiệu.", "Tên thương hiệu tối đa 100 ký tự.", "Đường dẫn logo tối đa 500 ký tự.".
- **Ghi chú thêm**: khi cả `name` lẫn `brand_color` sai, máy chủ chỉ trả lỗi `name` (dừng ở bước validate khai báo) — chấp nhận được, nhưng nếu muốn hiện đủ lỗi theo ô như FE thì cần gộp hai bước kiểm tra.

## L2 (FE, mức trung bình — A-06/A-03): sau đăng nhập không thấy chi nhánh được giao tới khi tải lại trang

- **Tái hiện**: đăng nhập `manager@sora.test` (hoặc `staff@sora.test`, `kitchen@sora.test`) bằng form `/login` → bị chuyển tới `/chon-chi-nhanh?redirect=/admin` và màn hiện "Tài khoản chưa được giao chi nhánh, vui lòng liên hệ chủ chuỗi." Dù DB có `user_branches` (manager: sora-q1 + sora-q3; staff/kitchen: sora-q1) và `GET /auth/me` trả đúng `branches`. Tải lại trang thì danh sách chi nhánh hiện đúng.
- **Nguyên nhân**: `POST /auth/login` chỉ trả user không có trường `branches`; `stores/auth.ts` `login()` gán `user` từ response đó và đặt `ready = true`, nên `init()` không gọi lại `/auth/me`.
- **Hướng sửa gợi ý**: cho `/auth/login` trả kèm `branches` (cùng shape `/auth/me`) hoặc gọi `fetchUser()` sau khi đăng nhập xong.
- **Đã xử lý khi chụp**: với vai trò khác Owner, sau khi đăng nhập mở lại URL/tải lại trang rồi mới kiểm tra menu và `/admin/brand` (xem `T-B10-testcase.md` mục 8–9).

## L3 (FE, nhẹ — B-02): ô chọn màu hiển thị màu dự phòng khi thương hiệu chưa có màu

- Seeder tạo `brand_settings.name = 'Sora'`, `brand_color = NULL`. Mở `/admin/brand`: ô nhập mã màu trống (đúng) nhưng ô chọn màu (`input[type=color]`) hiển thị `#d4380d` (màu dự phòng) trong khi thanh màu của khung xem trước trong suốt. Dễ gây hiểu nhầm `#d4380d` đang là màu đã lưu. Đề xuất hiển thị trạng thái trống rõ ràng (hoặc đồng bộ màu dự phòng giữa ô chọn và xem trước).

## L4 (đã biết từ A-14 L2, không phải lỗi mới của B-10)

- Ở 390 px và 820 px thanh trên quản trị bị cắt chữ: nhãn vai trò thành "T.", tiêu đề "Thương hiệu" thành "Thương hi..." (thấy trong `brand-errors-820.png`), nút đăng xuất chỉ còn biểu tượng ở 390. Không có cuộn ngang (`scrollWidth == innerWidth`).

## Ghi chú môi trường / khác biệt so với `docker compose`

- Docker Desktop không khởi động được trong phiên (WSL `docker-desktop` Stopped, không có quyền admin bật `com.docker.service`), nên **không dựng được MySQL 8 + Garage thật**. Đã dùng MariaDB riêng (datadir tạm, cổng 3307) và một server S3 tương thích tối giản (Node, cổng 3900) thay Garage.
- Luồng tải ảnh qua trình duyệt chạy hết với BE thật (presign → PUT → confirm → nén WebP → URL), **không gặp lại lỗi B-11** trong cấu hình thay thế này; tuy vậy cần xác nhận lại với `docker compose` + Garage thật (nhất là CORS và `AWS_URL` của web endpoint Garage) trước khi coi B-11 đã xong.
- Ảnh xem trước ảnh bìa sau khi BE xử lý là 400×400 (vuông) đúng thiết kế cắt vuông N-22.
