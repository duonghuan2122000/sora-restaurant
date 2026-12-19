# Danh sách task: K-05 — Thẻ quá ngưỡng đổi màu

**Mã PBI**: K-05
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [x] T001 Chuẩn bị môi trường chạy test: `app/fe` (`npm ci`, `.env`), `app/be` (`.env.testing` trỏ MySQL test)

## Pha 2: Foundational

- [x] T002 Thêm `kitchen_items::settings` (`GET /branches/{branch}/kitchen/settings`) tại `app/be/src/http/handlers/kitchen_items.rs` và route trong nhóm KITCHEN ở `app/be/src/routes/web.rs`
- [x] T003 Test quyền + giá trị ngưỡng cho endpoint mới tại `app/be/tests/kitchen_items.rs` (Bếp/Manager/Chủ đọc đúng, Staff 403, khác chi nhánh 403)

## Pha 3: User Story 1 - Thẻ quá ngưỡng đổi màu (Ưu tiên: P1) 🎯 MVP

**Mục tiêu**: Thẻ KDS có thời gian chờ đạt/vượt ngưỡng cảnh báo bếp của chi nhánh đổi màu cảnh báo.
**Tiêu chí kiểm thử độc lập**: unit `isOverdue` + view test thẻ 14/15 phút, ngưỡng cấu hình, fallback 15 khi lỗi.

- [x] T004 [P] [US1] Viết test unit/view cho ngưỡng và đổi màu trong `app/fe/src/__tests__/kds-board.spec.ts`
- [x] T005 [US1] Thêm `KITCHEN_ALERT_DEFAULT`, `fetchKitchenAlertMinutes`, `isOverdue` trong `app/fe/src/lib/kdsCards.ts`
- [x] T006 [US1] Tải ngưỡng + gắn class `sora-kds-card--alert` và style cảnh báo trong `app/fe/src/views/kds/KdsBoardView.vue`
- [x] T007 [US1] Chạy `npx vitest run`, `npm run build`, lint FE; `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` (phần liên quan) ở BE

## Pha cuối: Polish & Cross-cutting

- [x] T008 Cập nhật `app/fe/CLAUDE.md` (mục Màn KDS) và `docs/nghiep-vu.md` (ghi chú endpoint ngưỡng cho màn bếp)
- [x] T009 Ghi `.specify/specs/K-05/evidence/testcases.md` (và ảnh giao diện nếu chạy được app), ghi `.specify/specs/K-05/wiki-note.md`

## Sơ đồ phụ thuộc

```text
T001 → T002 → T003
T001 → T004 → T005 → T006 → T007 → T008 → T009
```

## Chiến lược triển khai

- MVP: US1 (T004–T007). Chỉ một user story; làm tuần tự T004 → T005 → T006.
