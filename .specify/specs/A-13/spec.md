# Đặc tả: Chốt ngưỡng khóa đăng nhập sai và bộ đếm dùng chung

**Mã PBI**: A-13
**Hạng mục lộ trình**: A-13

BE, 2 giờ, phụ thuộc A-02 (đã xong).

## Yêu cầu
- Ngưỡng giữ nguyên: 5 lần / (tài khoản + IP), 20 lần / IP, cửa sổ 15 phút. Chủ dự án đã xác nhận giữ nguyên ngưỡng hiện tại (2026-12-05).
- Bộ đếm lưu ở cache store `database` (không còn `CACHE_STORE=memory`): không mất khi khởi động lại, dùng chung nhiều tiến trình.
- Có test.

## Ngoài phạm vi
Đổi ngưỡng, đổi logic `auth::login`, chuyển sang redis.
