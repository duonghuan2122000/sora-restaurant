# Kế hoạch triển khai: Thời gian phục vụ trung bình

**Mã PBI**: R-07
**Liên kết spec**: .specify/specs/R-07/spec.md
**Ngày tạo**: 2026-12-20

## Ngữ cảnh kỹ thuật
BE Laravel for Rust + MySQL 8, FE Vue 3. Không migration (các mốc đã có trên `order_items`: created_at, confirmed_at, ready_at, served_at).

## Hợp đồng
`GET /branches/{branch}/reports/service-times?from&to` (Owner/Manager, chi nhánh được giao) →
`{branch_id, branch_name, from, to, lines, confirm, prepare, serve, total}`; mỗi chặng là `{seconds: int|null, lines: int}`.
`AVG(TIMESTAMPDIFF(SECOND, a, b))` làm tròn, trên món `served` có `served_at` trong khoảng ngày VN.

## Thiết kế / file
- `app/be/src/http/handlers/reports.rs` (dùng lại `date_range`), `app/be/src/routes/web.rs`
- `app/be/tests/service_time_report.rs`
- `app/fe/src/lib/serviceTimes.ts`, `views/admin/ServiceTimesView.vue`, router, `admin-nav.ts`

## Rủi ro
Đơn tự xác nhận làm chặng xác nhận kéo về 0 (chấp nhận, ghi ở spec). Không có hiến pháp dự án ngoài CLAUDE.md.
