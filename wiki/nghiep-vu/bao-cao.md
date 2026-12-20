---
title: Báo cáo (doanh thu & vận hành)
date: 2026-12-05
tags: [nghiep-vu, bao-cao, doanh-thu]
sources: [docs/nghiep-vu.md#9-báo-cáo--lộ-trình, prototype/index.html, prototype/README.md]
---

# Báo cáo

Dành cho Owner/Manager (xem [[vai-tro-va-quyen]]).

**"Doanh thu" = giá trị món đã phục vụ của các bàn đã đóng.** (quyết định đã chốt, không tự ý đổi — ghi ở `CLAUDE.md` gốc repo và `docs/nghiep-vu.md`).

## Nội dung báo cáo
- Giá trị món đã phục vụ theo ngày/tuần/tháng; số phiên, số món, giá trị trung bình mỗi bàn.
- Xem theo từng chi nhánh hoặc tổng hợp toàn chuỗi; **so sánh chi nhánh cạnh nhau** (chỉ Owner). Manager chỉ thấy chi nhánh mình.
- Top món bán chạy/bán ế theo số lượng và giá trị; theo danh mục, khung giờ, chi nhánh.
- Báo cáo hủy món: ai, chi nhánh nào, khi nào, lý do, giá trị (liên quan BR-09, xem [[quy-tac-nghiep-vu]]).
- Thời gian phục vụ trung bình: gọi → xác nhận → sẵn sàng → phục vụ, theo chi nhánh.
- Xuất Excel/CSV.

## Prototype
`prototype/index.html` đã minh họa: KPI, biểu đồ kỳ này so với kỳ trước, theo chi nhánh, món bán chạy, theo khung giờ (dữ liệu mẫu 60 ngày). Xem [[prototype-ui]].

## Lộ trình
MVP chỉ cần R-00…R-03 (doanh thu theo ngày/tuần/tháng của 1 chi nhánh). Top món, báo cáo hủy, thời gian phục vụ, tổng hợp/so sánh chi nhánh thuộc Đợt 4 — Làn R. Xem [[lo-trinh-trien-khai]].

**R-00 xong** (2026-12-07): seeder `orders()` (`app/be/database/seeders/orders.rs`) sinh dữ liệu mẫu nền cho báo cáo — 10 ngày × 2 chi nhánh, `table_sessions` đã `closed` kèm `order_batches`/`order_items` (đa số `served`, một số `cancelled`), có trường hợp biên (1 ngày trống, 1 phiên doanh thu = 0). Mở đường cho R-01/R-04/R-06/R-07. Xem [[trang-thai-code]].

## Liên quan
[[xu-ly-don-va-kds]] (nguồn dữ liệu: order_items đã phục vụ) · [[vai-tro-va-quyen]] (Owner vs Manager scope) · [[mo-hinh-du-lieu]] (`order_batches`, `order_items`, `table_sessions`)

## Báo cáo hủy món (2026-12-19)

- **R-06** (PR #233, BE+FE): `GET /branches/{branch}/reports/cancellations?from&to&page` (Owner/Manager), màn `/admin/reports/cancellations` (ai, chi nhánh, lúc nào, lý do, giá trị; 50 dòng/trang). Đóng bàn cưỡng bức ghi người hủy, `cancelled_at`, lý do "Đóng bàn". Toàn chuỗi để R-09; chưa lọc theo người/lý do, chưa xuất CSV.

## Thời gian phục vụ

- **R-07** (PR #237, BE+FE): `GET /branches/{branch}/reports/service-times?from&to` (Owner/Manager), màn `/admin/reports/service-times`. Tính theo dòng món `served` (mọi phiên, không nhân số lượng), lọc ngày phục vụ giờ VN (mặc định 7 ngày, tối đa 92); dòng thiếu mốc không tính vào chặng đó; đơn tự xác nhận có chặng xác nhận = 0. Chưa chia theo ngày/trạm, chưa xuất CSV.
