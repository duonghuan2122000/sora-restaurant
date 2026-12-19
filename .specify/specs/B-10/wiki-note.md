# Wiki note — B-10: Chụp bằng chứng giao diện màn thương hiệu trên backend thật

- **Đã làm gì**: không đổi code ứng dụng. Dựng BE thật (MariaDB 12.3.2 cổng 3307 datadir tạm + `sora-restaurant-be` cổng 8000 + S3 tương thích tối giản cổng 3900 thay Garage + Vite 5173), dùng `agent-browser`/Chrome headless chụp `/admin/brand` ở 390/820/1280 px với Owner seeder (xem, sửa+lưu, lỗi theo ô, tải logo/ảnh bìa thật), kiểm tra manager/staff/kitchen không thấy mục "Thương hiệu" và bị chuyển về `/admin`.
- **Bằng chứng**: `.specify/specs/B-02/evidence/` (15 ảnh `brand-*.png` + `T-B10-testcase.md`); lỗi tại `.specify/specs/B-10/evidence/loi-phat-hien.md`.
- **Kết quả chính**: 9/10 kịch bản PASS (gồm tải logo/ảnh bìa thật qua BE, cắt vuông WebP, không cuộn ngang 3 độ rộng); 1 FAIL do L1.
- **Quyết định/quy tắc mới**: không có thay đổi nghiệp vụ. Dùng MariaDB riêng + S3 giả lập vì Docker daemon không chạy trong phiên; cần chạy lại `docker compose` + Garage thật để xác nhận B-11.
- **Lỗi phát hiện**:
  - **L1 (BE, B-01/N-12)**: `PUT /brand` trả 422 tiếng Anh cho luật `required`/`max_length` (`name`, `logo_url`) do message mặc định của `laravel-rust`; luật màu đã tiếng Việt.
  - **L2 (FE, A-06/A-03)**: `POST /auth/login` không trả `branches`; store `login()` gán `user` từ response và `ready=true` nên manager/staff/kitchen bị `/chon-chi-nhanh` báo "chưa được giao chi nhánh" tới khi tải lại trang.
  - **L3 (FE, B-02, nhẹ)**: `brand_color` null → ô mã màu trống đúng nhưng ô chọn màu hiện `#d4380d` dự phòng, xem trước trong suốt.
  - **L4**: thanh trên admin cắt chữ ở 390/820 px (đã biết từ A-14 L2).
- **Trang wiki nên cập nhật**: `wiki/cong-nghe/` hoặc trang bằng chứng/kiểm thử của B-02 (bổ sung ảnh thật), trang A-06 (L2 đăng nhập chọn chi nhánh), trang B-01/N-12 (L1 thông báo lỗi), và ghi chú B-11 chưa xác nhận lại với Garage thật.
