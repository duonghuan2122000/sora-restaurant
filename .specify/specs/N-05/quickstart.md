# Khởi động nhanh N-05

Điều kiện và các bước chạy backend/frontend như `.specify/specs/N-04/quickstart.md`.

1. Mở `http://localhost:5173/spike/auth`, đăng nhập bằng người dùng thử (N-01).
2. Mở `http://localhost:5173/spike/echo-private`: trang báo "Được phép" cho `spike.private` và "Bị từ chối" cho `spike.denied`.
3. Phát sự kiện: `curl -X POST http://127.0.0.1:8000/api/realtime/spike/private` — trang hiện sự kiện trong 2 giây.
4. Đăng xuất (hoặc dùng cửa sổ ẩn danh), mở lại trang: cả hai kênh "Bị từ chối", không nhận sự kiện.
