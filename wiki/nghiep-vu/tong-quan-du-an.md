---
title: Tổng quan dự án Sora Restaurant
date: 2026-12-05
tags: [tong-quan, nghiep-vu]
sources: [docs/nghiep-vu.md, CLAUDE.md]
---

# Tổng quan dự án

Sora Restaurant là app web menu QR cho **chuỗi quán của chính chủ dự án** — không phải SaaS bán cho thương hiệu khác. Khách quét QR tại bàn → xem menu → tự gọi món; nhân viên xác nhận; bếp làm món; chủ chuỗi quản lý menu/giá/chi nhánh/doanh thu.

## Mục tiêu
- Giảm thời gian chờ nhân viên đưa menu/ghi order, giảm sai sót ghi món.
- Chủ quán đổi giá, thêm món, báo hết món trong vài giây.
- Đơn đi thẳng xuống bếp/quầy theo bàn, trạng thái rõ ràng.

## Phạm vi MVP
**Trong phạm vi**: menu số theo bàn, giỏ hàng, gửi đơn, gọi thêm món, gọi nhân viên; trang quản trị menu/giá/bàn/QR/đơn; màn bếp; báo cáo bán hàng cơ bản; **đa chi nhánh một thương hiệu**.

**Ngoài phạm vi MVP** (giai đoạn sau, xem [[lo-trinh-trien-khai]]): mang đi đặt trước, tích điểm, in phiếu bếp nhiệt, menu 2 ngôn ngữ.

## Đối tượng dùng
Hệ thống nội bộ cho chuỗi quán của chính dự án: **một thương hiệu, nhiều chi nhánh**, 5–50 bàn mỗi điểm. Khách dùng điện thoại có camera + trình duyệt, không cài app, không đăng ký.

## Quyết định đã chốt (không tự ý đổi)

- **Không có thanh toán**: không thu tiền, không QR chuyển khoản, không phí phục vụ/VAT, không hóa đơn điện tử. Phiên bàn chỉ `open → closed`.
- **Đa chi nhánh, một thương hiệu**: menu chung do Owner quản lý; mỗi chi nhánh ghi đè giá/trạng thái/bật-tắt bán/khung giờ. Giá hiệu lực = giá chi nhánh nếu có, không thì giá chung. Xem [[menu-va-da-chi-nhanh]].
- **Không multi-tenant**: không cột tenant; thông tin thương hiệu là 1 bản ghi (`brand_settings`). Dữ liệu vận hành gắn `branch_id`. Xem [[mo-hinh-du-lieu]].
- **Món riêng chi nhánh** phải Owner duyệt mới lên menu. Xem [[mon-rieng-va-duyet]].
- **Mặc định nhân viên xác nhận đơn** trước khi xuống bếp (`branches.auto_confirm = false`). Xem [[xu-ly-don-va-kds]].
- 5 vai trò: owner, manager, staff, kitchen, guest (không đăng nhập). Xem [[vai-tro-va-quyen]].
- Giá luôn tính lại ở server khi gửi đơn; đơn lưu snapshot tên/giá. Tiền là **số nguyên VNĐ**.
- "Doanh thu" = giá trị món đã phục vụ của các bàn đã đóng.

## Cấu trúc repo

```
docs/         Nghiệp vụ và yêu cầu phi chức năng (nguồn thẩm quyền)
prototype/    Prototype HTML tĩnh — xem [[prototype-ui]]
app/be/       Backend API — Laravel for Rust 0.1.6 — xem [[kien-truc-cong-nghe]], [[trang-thai-code]]
app/fe/       Frontend — Vue 3 + shadcn-vue — xem [[kien-truc-cong-nghe]], [[trang-thai-code]]
wiki/         Wiki này
```

## Index các page khác
Xem [[index]] để có danh mục đầy đủ.
