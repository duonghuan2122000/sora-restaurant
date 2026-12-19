# Kế hoạch B-10: Chụp bằng chứng giao diện màn thương hiệu trên backend thật

**Mã PBI**: B-10 · **Hạng mục lộ trình**: B-10 · **Chế độ**: gọn (`--batch`, không sửa `docs/lo-trinh.md`, `wiki/`)

## Phạm vi và file

- Không sửa mã ứng dụng (chỉ chụp bằng chứng + ghi lỗi).
- Thêm ảnh + ghi chú vào `.specify/specs/B-02/evidence/` (theo tiêu chí xong): `brand-<trạng-thái>-<độ-rộng>.png`, test case `T-B10-testcase.md`, log nếu có.
- Thêm `.specify/specs/B-10/evidence/loi-phat-hien.md` (lỗi phát hiện khi chạy thật, nếu có) và `.specify/specs/B-10/wiki-note.md`.
- Cập nhật `app/fe/CLAUDE.md`? Không — không đổi code/hành vi.

## Môi trường dựng backend thật

- Ưu tiên `docker compose` sẵn có ở repo (db MySQL 8 + Garage + be + fe, đã gồm sửa B-11 cho tải ảnh); cần file `.env` tạm ở gốc (không commit, không ghi giá trị bí mật vào tài liệu).
- Phương án dự phòng: MariaDB cục bộ đang chạy cổng 3306 với thông tin mẫu ghi trong `app/be/.env.example` (`sora:secret`, DB `sora_restaurant`), `cargo run -- migrate:fresh --seed`, chạy BE `cargo run` (8000) và FE `npm run dev` (5173). Khi không có Garage thì tải ảnh thật có thể lỗi (đúng như B-11) — ghi nhận thành lỗi, không giả ảnh.
- Trình duyệt: ưu tiên `agent-browser`; nếu thiếu dùng Playwright cài tạm ngoài repo (hoặc điều khiển Chrome/Edge headless qua CDP bằng Node) để chụp ảnh. Không sửa `package.json` của dự án.

## Quyết định kỹ thuật chính

- Chỉ dùng tài khoản mẫu seeder (`owner|manager|staff|kitchen@sora.test`, mật khẩu `password`); không sửa seeder.
- Mỗi kịch bản (xem, sửa+lưu, lỗi theo ô phía FE, lỗi máy chủ theo ô, tải logo/ảnh bìa, vai trò khác không thấy mục) đo `scrollWidth <= innerWidth` và chụp đủ 390/820/1280 px.
- Dọn dữ liệu thử bằng `migrate:fresh --seed` lại sau khi chụp nếu cần (DB dev cục bộ/docker volume tạm).
- Tắt các tiến trình/container đã tự bật khi xong (chỉ dừng thứ mình khởi động).

## Rủi ro / lỗi đã biết

- B-11: tải ảnh qua trình duyệt chưa được kiểm chứng thật; nếu fail, ghi lỗi kèm bước tái hiện vào `loi-phat-hien.md`.
- A-14: seeder MySQL 8 cần `--explicit-defaults-for-timestamp=OFF` (đã có trong compose); MariaDB cục bộ tự gán timestamp.
- Không có quyền admin/Docker daemon có thể không lên → ghi rõ phần không chụp được.
- BR liên quan: mục 2 (vai trò Owner so với Manager/Staff/Kitchen), mục 4.6 (thương hiệu – B-01/B-02); không thay đổi nghiệp vụ.
