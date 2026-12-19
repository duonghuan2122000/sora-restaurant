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

## Menu chung chi nhánh, chỉ xem (D-09)

- `GET /api/customer/branches/{code}/menu` — công khai, không tạo phiên bàn, dùng chung `menu_cache::for_branch` với menu khách E-11. Trả `{branch: {id, code, name}, categories}` (cùng `EffectiveItem`); 404 `invalid_branch_code`, 409 `branch_unavailable` (chi nhánh `paused`/`closed`). Code `handlers/customer_menu.rs` (`branch_menu`), test `tests/customer_branch_menu.rs`.
- FE: route `/m/b/:branchCode` → `BranchMenuView.vue` (`lib/customerMenu.ts`: `BranchMenu`, `fetchBranchMenu`), chỉ xem thực đơn — không giỏ hàng, không nút gọi món/gọi nhân viên, bấm món không mở `ItemDetailSheet`/`CustomerFooter`; dùng lại `MenuHeader` (ẩn dòng "Bàn" khi tên bàn rỗng), `CategoryBar`, `MenuItemList` với `:branch-open="false"`. Test `src/__tests__/branch-menu.spec.ts`.
- URL QR chung: `<origin>/m/b/<mã-chi-nhánh>` (`lib/tables.ts::branchQrUrl`); nút tải QR chi nhánh ở `TableListView.vue` (`downloadQr(..., 'chi-nhanh', ...)`). Lưu ý: `qrUrl` của D-07 sinh `/m/<mã-chi-nhánh>/<token-bàn>`, lệch với route khách `/m/t/:token` — cần xem lại ở hạng mục riêng.

## Liên quan
[[ban-va-qr]] · [[luong-khach-goi-mon]] · [[mo-hinh-du-lieu]] · [[quy-tac-nghiep-vu]] (BR-15) · [[lo-trinh-trien-khai]] (Làn F)
