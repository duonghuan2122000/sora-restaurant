---
title: API quét QR mở/tham gia phiên bàn
date: 2026-12-06
tags: [cong-nghe, ban, qr, phien, f-02]
sources: [.specify/specs/F-02/wiki-note.md, .specify/specs/F-02/contracts/scan.md, app/be/src/http/handlers/customer_sessions.rs, app/be/src/services/table_sessions.rs, app/be/src/routes/api/customer.rs, app/be/tests/customer_scan.rs]
---

# API quét QR mở/tham gia phiên bàn

Hạng mục F-02. Nghiệp vụ: [[ban-va-qr]], [[luong-khach-goi-mon]]. Bảng `table_sessions`: xem [[mo-hinh-du-lieu]].

- `POST /api/customer/scan/{token}` — công khai, không đăng nhập.
- Xác định bàn/chi nhánh **chỉ qua `tables.qr_token`** (BR-15 — không tin bất kỳ mã chi nhánh nào client gửi).
- Kiểm tra theo thứ tự: token hợp lệ → bàn `active` → chi nhánh `status == 'active'`.
- Mã lỗi riêng: `invalid_qr_token` (404), `table_inactive` (409), `branch_unavailable` (409 — gộp chung trạng thái chi nhánh `paused` và `closed`, khách không cần phân biệt).
- Khi hợp lệ: chưa có phiên `open` → tạo phiên mới (`201`, `joined: false`); đã có → trả về đúng phiên đó (`200`, `joined: true`). Chống tạo trùng phiên khi nhiều yêu cầu đồng thời bằng `SELECT ... FOR UPDATE` trong `db::transaction`.
- Response không trả `opened_at` dạng datetime (tránh phụ thuộc kiểu ngày giờ chưa dùng trong dự án; chỉ trả `token`/`status`).
- Chưa có rate limit ở F-02 — để lại cho hạng mục có yêu cầu rõ (G-01, H-03).
- Phía FE (F-03): QR trỏ tới `/m/t/:token` (BE/D-xx sinh URL này); `ScanView.vue` gọi scan rồi lưu phiên vào `sessionStorage` khóa `sora-customer-session` (`stores/customerSession.ts`); 3 mã lỗi F-02 có thông báo riêng, `network_error` có nút thử lại; `CustomerHomeView.vue` hiện subtitle thật. Test `src/__tests__/customer-scan.spec.ts`.

## Liên quan
[[ban-va-qr]] · [[luong-khach-goi-mon]] · [[mo-hinh-du-lieu]] · [[quy-tac-nghiep-vu]] (BR-15) · [[lo-trinh-trien-khai]] (Làn F)
