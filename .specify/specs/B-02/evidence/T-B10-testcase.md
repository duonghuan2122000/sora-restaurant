# Test case B-10: Bằng chứng giao diện màn Thương hiệu (`/admin/brand`) trên backend thật

**Ngày chạy**: 2026-12-19 · **Trình duyệt**: `agent-browser` 0.45.1 (npx) + Chrome 158 headless · **Công cụ**: `npx --yes agent-browser --session b10-119354b49ab4`

## Môi trường dựng (backend thật)

- **DB**: MariaDB 12.3.2 cài sẵn trên máy, chạy thêm một instance riêng ở cổng **3307** với datadir tạm (`%TEMP%/b10/db`, `--skip-grant-tables`), DB `sora_restaurant`; `cargo run -- migrate:fresh --seed` thành công (29 migrations, seeder N-11).
- **BE**: binary `sora-restaurant-be.exe` build từ code hiện tại của worktree, cổng 8000, `.env` trỏ DB 3307 + S3 cục bộ.
- **Kho ảnh**: Docker Desktop/daemon **không chạy** trong phiên (WSL `docker-desktop` Stopped, không có quyền admin bật `com.docker.service`) nên không dựng được Garage. Dùng server tương thích S3 tối giản viết bằng Node ở cổng 3900 (PUT/GET/HEAD/DELETE path-style + CORS) thay Garage: toàn bộ luồng thật của BE vẫn chạy (presign → browser PUT → confirm → BE kiểm tra byte/nén WebP → URL hiển thị). **Chưa xác nhận lại B-11 với Garage thật** trong phiên này.
- **FE**: `npx vite` cổng 5173, `app/fe/.env` trỏ `VITE_API_URL=http://localhost:8000`.
- Tài khoản dùng từ seeder: `owner@sora.test`, `manager@sora.test`, `staff@sora.test`, `kitchen@sora.test` (mật khẩu `password`).

## Kết quả

| # | Kịch bản | Input | Kỳ vọng | Thực tế | Ảnh (cùng thư mục này) | Kết quả |
|---|----------|-------|---------|---------|------------------------|---------|
| 1 | Owner xem `/admin/brand` ban đầu (seeder: tên `Sora`, màu/logo/ảnh bìa null) | 390 / 820 / 1280 px | Form hiện tên, ô màu/logo/ảnh bìa trống như dữ liệu; không cuộn ngang | Đúng; `scrollWidth == innerWidth` ở cả 3 độ rộng | `brand-view-390.png`, `brand-view-820.png`, `brand-view-1280.png` | PASS |
| 2 | Owner sửa tên + màu, bấm Lưu | `Sora B10`, màu `#1a7f37` | Báo "Đã lưu thông tin thương hiệu."; API trả giá trị mới | Đúng; `GET /api/brand` sau lưu trả `brand_color: "#1a7f37"`, tên mới | `brand-saved-1280.png` | PASS |
| 3 | Lỗi theo ô phía giao diện | Tên rỗng, màu `xanh` | Lỗi tiếng Việt ngay dưới đúng ô, không gửi lưu | "Vui lòng nhập tên thương hiệu." / "Màu phải có dạng #RRGGBB, ví dụ #D4380D." | `brand-errors-390.png`, `brand-errors-820.png`, `brand-errors-1280.png` | PASS |
| 4 | Lỗi máy chủ 422 theo ô (gọi thật `PUT /brand` bằng phiên Owner) | Tên rỗng; tên 101 ký tự; logo > 500 ký tự; màu `xanh` | 422 `errors.<trường>` có thông báo tiếng Việt | `brand_color` đúng tiếng Việt: "Màu chủ đạo phải có dạng #RRGGBB."; còn `name`/`logo_url` trả **tiếng Anh** ("The name field is required.", "...must not be greater than 100 characters.", "...logo url field...") — xem L1 ở `loi-phat-hien.md`. Không bấm được qua UI vì client chặn cùng luật | — | FAIL (L1) |
| 5 | Tải logo thật | PNG 256×256 (1 KB, vòng tròn đỏ) | Ảnh tải lên, xem trước, lưu vào thương hiệu | "Đã tải ảnh xong."; preview logo `naturalWidth=256`; BE trả `uploads/logo/<uuid>.webp` | `brand-saved-*.png` | PASS |
| 6 | Tải ảnh bìa thật | PNG 1200×400 (19 KB, nền xanh chuyển sắc) | Ảnh tải lên, xem trước, lưu vào thương hiệu | "Đã tải ảnh xong."; BE cắt vuông 400×400 WebP; preview hiển thị | `brand-saved-*.png` | PASS |
| 7 | Lưu rồi tải lại trang | — | Form hiện đúng tên, màu, logo, ảnh bìa vừa lưu | Đúng; ảnh tải được từ URL BE trả; `scrollWidth == innerWidth` ở 390/820/1280 | `brand-saved-390.png`, `brand-saved-820.png`, `brand-saved-1280.png` | PASS |
| 8 | Manager / Staff / Kitchen xem menu quản trị | Mở `/admin` sau khi đăng nhập + tải lại trang | Không có mục "Thương hiệu" | `hasBrandNav=false` cho cả 3 vai trò | `brand-menu-manager-1280.png`, `brand-menu-staff-1280.png`, `brand-menu-kitchen-1280.png` | PASS |
| 9 | Manager / Staff / Kitchen mở trực tiếp `/admin/brand` | Nhập URL | Bị chuyển về `/admin` | Cả 3 vai trò đều về `/admin` (heading "Tổng quan") | `brand-denied-manager-1280.png`, `brand-denied-staff-1280.png`, `brand-denied-kitchen-1280.png` | PASS |
| 10 | Không cuộn ngang | 390 / 820 / 1280 px | `scrollWidth <= innerWidth` | Đúng ở cả 3 độ rộng cho mọi trạng thái đã chụp | — | PASS |
| 11 | (Ghi nhận ngoài phạm vi) Đăng nhập Manager/Staff/Kitchen | Đăng nhập bằng form | Vào thẳng màn làm việc / chọn chi nhánh với danh sách chi nhánh | Bị đưa tới `/chon-chi-nhanh` và báo "Tài khoản chưa được giao chi nhánh…" cho tới khi tải lại trang; xem L2 | — | FAIL (L2) |

## Ghi chú

- Ảnh đều chụp từ trình duyệt thật trên BE thật + DB thật; ảnh không chỉnh sửa.
- Lỗi phát hiện chi tiết ở `.specify/specs/B-10/evidence/loi-phat-hien.md`.
- Danh sách ảnh: `brand-view-{390,820,1280}.png`, `brand-errors-{390,820,1280}.png`, `brand-saved-{390,820,1280}.png`, `brand-menu-{manager,staff,kitchen}-1280.png`, `brand-denied-{manager,staff,kitchen}-1280.png`.
