# Danh sách Task: Định dạng tiền VNĐ, giờ, ngày dùng chung

**Mã PBI**: N-14
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Cài phụ thuộc frontend tại app/fe (npm ci) để chạy được test/lint/build

## Pha 2: Foundational

- [X] T002 Tạo app/fe/src/lib/format.ts với `formatVnd`, `formatTime`, `formatDate`, `formatDateTime`, `formatTimeRange`, `formatSellFrom`

## Pha 3: User Story 1 - Hiển thị nhất quán tiền/giờ/ngày (Ưu tiên: P1)

**Mục tiêu**: các hàm dùng chung đúng theo kịch bản chấp nhận.
**Tiêu chí kiểm thử độc lập**: `npm run test:unit` qua.

- [X] T003 [US1] Viết test unit tại app/fe/src/__tests__/format.spec.ts phủ mọi kịch bản chấp nhận và trường hợp biên

## Pha cuối: Polish

- [X] T004 Chạy `npm run build`, `npm run test:unit`, `npm run lint`; lưu bằng chứng vào .specify/specs/N-14/evidence/

## Chiến lược triển khai

MVP = toàn bộ (1 story). Thứ tự T001 → T004.
