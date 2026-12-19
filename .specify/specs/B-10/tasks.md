# Danh sách Task: B-10 — Chụp bằng chứng giao diện màn thương hiệu trên backend thật

**Mã PBI**: B-10
**Nguồn**: plan.md, spec.md (chế độ gọn)

- [X] T001 Dựng backend thật: khởi động DB + Garage + BE (và FE) bằng `docker compose` hoặc MariaDB cục bộ + `cargo run -- migrate:fresh --seed` + `npm run dev`; xác nhận đăng nhập `owner@sora.test` qua API (`docs/lo-trinh.md` không sửa)
- [X] T002 Chuẩn bị trình duyệt tự động chụp ảnh (`agent-browser`, hoặc Playwright/Chrome headless cài ngoài repo) và kịch bản chụp 3 độ rộng 390/820/1280
- [X] T003 [US1] Chụp `/admin/brand` với Owner từ seeder: xem dữ liệu đang lưu, sửa tên/màu + lưu thành công, lỗi theo ô (tên rỗng, màu sai, lỗi máy chủ 422), tải logo và ảnh bìa thật; đo cuộn ngang; lưu ảnh vào `.specify/specs/B-02/evidence/`
- [X] T004 [US1] Kiểm tra vai trò khác (manager, staff, kitchen): không thấy mục "Thương hiệu" trong menu; mở trực tiếp `/admin/brand` bị chuyển về `/admin`; chụp ảnh vào `.specify/specs/B-02/evidence/`
- [X] T005 Viết file test case `.specify/specs/B-02/evidence/T-B10-testcase.md` (bảng kịch bản, kết quả PASS/FAIL, tên ảnh) và `.specify/specs/B-10/evidence/loi-phat-hien.md` (mọi lỗi phát hiện, hoặc ghi rõ không có lỗi / phần không chụp được)
- [X] T006 Dọn môi trường (dừng BE/FE/container do mình bật; không sửa code app), ghi `.specify/specs/B-10/wiki-note.md`; chạy lại kiểm tra không phát sinh thay đổi ngoài phạm vi

## Sơ đồ phụ thuộc

T001 → T002 → T003/T004 → T005 → T006.
