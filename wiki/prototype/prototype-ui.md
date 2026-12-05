---
title: Prototype UI/UX
date: 2026-12-05
tags: [prototype, ui, thiet-ke]
sources: [prototype/index.html, prototype/README.md]
---

# Prototype UI/UX

Bản chạy thử giao diện: 1 file HTML tĩnh (`prototype/index.html`, ~645 dòng, không cần build), dữ liệu mẫu lưu trong `localStorage` trình duyệt. Theo `docs/nghiep-vu.md`. Dùng QRCode.js (CDN) để vẽ QR demo.

## Nội dung demo
- **Vai trò demo** đổi được ở thanh trên: Chủ chuỗi, Quản lý CN, Phục vụ, Bếp/Bar — khớp [[vai-tro-va-quyen]] (trừ Guest, xem riêng ở "Khách (demo)").
- **Doanh thu**: KPI, biểu đồ kỳ này/kỳ trước, theo chi nhánh, món bán chạy, theo khung giờ — dữ liệu mẫu 60 ngày. Khớp [[bao-cao]].
- **Phục vụ**: sơ đồ bàn, xác nhận lượt gọi, chờ bưng, yêu cầu gọi nhân viên, đóng bàn. Khớp [[xu-ly-don-va-kds]], [[ban-va-qr]].
- **Bếp/Bar**: phiếu theo trạm, cũ nhất lên đầu. Khớp [[xu-ly-don-va-kds]].
- **Thực đơn**: menu chung, giá/trạng thái/bật-tắt bán riêng từng chi nhánh. Khớp [[menu-va-da-chi-nhanh]].
- **Duyệt món**: Quản lý đề xuất món riêng, Chủ chuỗi duyệt/từ chối. Khớp [[mon-rieng-va-duyet]].
- **Bàn & QR**: QR theo bàn, đổi QR, cài đặt xác nhận đơn. Khớp [[ban-va-qr]].
- **Khách (demo)**: màn điện thoại khi quét QR. Khớp [[luong-khach-goi-mon]].
- **Thông báo**: chuông + toast theo vai trò/chi nhánh; mở 2 tab để thấy đồng bộ (minh họa ý tưởng [[thoi-gian-thuc]], dù prototype tĩnh không có WebSocket thật — đồng bộ qua `localStorage` + polling/event giữa tab).

Đã kiểm tra ở 390px, 820px, 1366px — khớp mục tiêu mobile-first trong [[kien-truc-cong-nghe]].

## Phong cách thiết kế
Voice: công cụ làm việc hằng ngày cho chuỗi nhà hàng — bình tĩnh, dày đặc thông tin, xem nhanh. Giao diện kiểu shadcn/ui: nền zinc trung tính, 1 màu mực, màu trạng thái chỉ dùng nơi có nghĩa (amber=chờ, blue=đang làm, green=sẵn sàng, red=cảnh báo). Font Inter. Hỗ trợ `light-dark()` CSS cho sáng/tối. Responsive: mobile = header + bottom nav; iPad = icon rail; laptop = sidebar 240px.

## Dữ liệu mẫu đáng chú ý (hàm `seed()`)
- 3 chi nhánh mẫu: Sora Quận 1 (b1), Sora Thảo Điền (b2), Sora Cầu Giấy (b3) — minh họa đa chi nhánh một thương hiệu.
- Món riêng theo chi nhánh với đủ 3 trạng thái duyệt: `x1` đã duyệt (Bún chả Hà Nội, chi nhánh b3), `x2`/`x3` đang `pending`, `x4` bị `rejected` kèm lý do, `x5` đã `approved` nhưng có `draft` chờ duyệt lại sửa giá/mô tả — khớp đúng luồng [[mon-rieng-va-duyet]].
- Ghi đè chi nhánh mẫu (`ov`): b2 có `i7` sold-out và `i9` giá riêng; b3 có `i9` giá riêng và `i4` tắt bán — minh họa `branch_item_overrides`.
- Nhóm tùy chọn mẫu: Cỡ tô (bắt buộc, chọn 1), Thêm (0–3), Mức đường (bắt buộc, chọn 1), Size ly (bắt buộc, chọn 1) — khớp [[menu-va-da-chi-nhanh]] mục biến thể/tùy chọn.
- Phiên bàn mẫu minh họa đủ trạng thái món: `pending`, `cooking`, `ready`, `served` và yêu cầu gọi nhân viên (`req`: `call`, `need`).

## Vai trò cho FE thật
Prototype là tham khảo UX/UI, không phải nguồn code dùng lại trực tiếp (FE thật là Vue 3 + shadcn-vue component thật, không phải HTML/CSS/JS thuần). Xem `CLAUDE.md` gốc repo: "prototype/index.html — Bản chạy thử giao diện (HTML tĩnh) — tham khảo UX/UI cho frontend thật".

## Liên quan
[[kien-truc-cong-nghe]] · [[tong-quan-du-an]] · Mọi page nghiệp vụ (đối chiếu UI mẫu)
