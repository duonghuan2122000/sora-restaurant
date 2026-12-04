# Mã nguồn Sora Restaurant

| Thư mục | Nội dung |
| --- | --- |
| [`be/`](be/) | Backend API: Laravel for Rust 0.1.6, MySQL, Garage S3, Reverb |
| [`fe/`](fe/) | Frontend: Vue 3 (create-vue) + shadcn-vue, gọi API backend |

Chạy song song: backend ở `http://127.0.0.1:8000`, frontend ở `http://localhost:5173` (`FRONTEND_URL` / `VITE_API_URL` trỏ vào nhau). Trang chủ frontend gọi `GET /api/health` để kiểm tra kết nối.

Nghiệp vụ và yêu cầu kỹ thuật: [`../docs`](../docs).
