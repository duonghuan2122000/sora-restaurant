---
title: Lộ trình triển khai (đợt & làn)
date: 2026-12-05
tags: [lo-trinh, ke-hoach]
sources: [docs/lo-trinh.md]
---

# Lộ trình triển khai

`docs/lo-trinh.md` chia lộ trình MVP thành **hạng mục dưới 4 giờ** để nhiều người/phiên Claude làm song song. Nghiệp vụ chi tiết vẫn theo `docs/nghiep-vu.md`; file lộ trình chỉ ghi phạm vi, ước lượng, phụ thuộc, tiêu chí xong.

## Nguyên tắc chia việc
- Mỗi hạng mục 1–3 giờ (gồm test + tự kiểm tra); vượt 4 giờ → tách `X-nna`/`X-nnb`.
- Một hạng mục = một PR nhỏ: nhóm endpoint (BE) hoặc 1 màn/phần màn (FE) hoặc 1 migration+model. BE/FE của cùng tính năng là 2 hạng mục riêng.
- Hợp đồng API đi trước: BE chốt kiểu dữ liệu trong `app/fe/src/types/` ngay ở PR đầu. FE làm trước bằng dữ liệu giả khi phụ thuộc ghi `(hđ)`.
- Mỗi làn sở hữu bảng riêng — tránh đụng migration của nhau.
- Đánh dấu trạng thái trong ô Mã: `🚧 N-01` đang làm, `✅ N-01` đã merge + mọi kiểm tra qua. Skill `/sora-new-feature` đọc dấu này để tự chọn hạng mục kế tiếp.

## Định nghĩa "xong" (mọi hạng mục)
Đúng nghiệp vụ + BR liên quan; phân quyền kiểm ở server theo vai trò/chi nhánh; có test (BE: `cargo test`, FE: `npm run test:unit`); qua `cargo fmt --check`/`clippy`/`npm run build`/`npm run lint`; dùng được ở 390/820/≥1280px; thao tác cần nhật ký đã ghi `audit_logs`.

## Các đợt & làn

```mermaid
flowchart LR
    N[Đợt 0 Nền tảng] --> A[Làn A Tài khoản]
    N --> B[Làn B Thương hiệu & chi nhánh]
    A --> C[Làn C Menu chung]
    B --> D[Làn D Bàn & QR]
    B --> E[Làn E Ghi đè chi nhánh]
    C --> E
    D --> F[Làn F Khách xem menu & giỏ]
    E --> F
    F --> H[Làn H Gửi đơn & đơn của bàn]
    H --> S[Làn S Nhân viên phục vụ]
    H --> K[Làn K Bếp - KDS]
    F --> G[Làn G Gọi nhân viên]
    N --> RT[Làn RT Thời gian thực]
    RT --> S
    RT --> K
    C --> P[Làn P Món riêng chi nhánh]
    E --> Q[Làn Q Lịch sử & sửa giá hàng loạt]
    S --> R[Làn R Báo cáo]
```

| Đợt | Làn | Bảng sở hữu | Nội dung |
| --- | --- | --- | --- |
| 0 — Nền tảng | — | — | Spike (auth ✅, Garage ✅, Reverb + queue ✅ N-03, Echo Vue ✅ N-04, `broadcasting/auth` ✅ N-05), migration gốc (`brand_settings`, `branches`, `users`, `user_branches`, `audit_logs`), seeder, quy ước lỗi, layout FE, CI |
| 1 — Dữ liệu gốc | A Tài khoản & phân quyền | `users`, `user_branches` | |
| 1 | B Thương hiệu & chi nhánh | `brand_settings`, `branches` | |
| 1 | C Menu chung | `categories`, `menu_items`, `option_groups`, `options`, `item_option_groups` | |
| 1 | D Khu vực, bàn & QR | `areas`, `tables` | |
| 2 — Menu theo chi nhánh & trang khách | E Ghi đè theo chi nhánh | `branch_item_overrides`, `branch_option_overrides` | |
| 2 | F Khách xem menu & giỏ | `table_sessions` (tạo phiên) | |
| 3 — Đơn, phục vụ, bếp | H Gửi đơn & đơn của bàn | `order_batches`, `order_items` | |
| 3 | S Nhân viên phục vụ | `table_sessions` (đóng/chuyển/gộp) | |
| 3 | K Màn hình bếp (KDS) | — | |
| 3 | G Gọi nhân viên | `service_requests` | |
| 3 | RT Thời gian thực | — | Kênh broadcasting cho các làn khác |
| 4 — Báo cáo, giá, món riêng | R Báo cáo | — (chỉ đọc) | |
| 4 | Q Lịch sử giá & sửa giá hàng loạt | `price_history` | |
| 4 | P Món riêng chi nhánh & duyệt | `item_approvals`, cột `approval_status` | |

## Mốc demo

| Mốc | Cần xong | Demo được |
| --- | --- | --- |
| **M1 — Menu số** | Đợt 0; A-01…A-05; B-03…B-06; C-01…C-12; D-01…D-07; E-01…E-06,E-10,E-11; F-01…F-12 | Quét QR thật → xem menu đúng chi nhánh, đúng giá, cho món vào giỏ |
| **M2 — Gọi món trọn vòng** | H-01…H-07; S-01,S-02,S-07,S-09…S-11; K-01…K-04; RT-01,RT-03…RT-06 | Khách gửi đơn → NV xác nhận → bếp làm → phục vụ → đóng bàn, cập nhật tức thời |
| **M3 — Vận hành đủ (MVP)** | Mọi hạng mục còn lại đợt 0–3, R-00…R-03 | Chạy thử thật tại 1 chi nhánh |
| **M4 — Chuỗi** | Đợt 4 còn lại (P, Q, R) | Nhiều chi nhánh, Owner duyệt món, so sánh chi nhánh |

**Đã xong** (theo `docs/lo-trinh.md`): N-01…N-21 trừ N-10, N-11; A-01, A-02, A-04, A-05, A-06, A-07, A-08, A-09, A-10, A-11, A-12, A-13, A-14, C-07, E-10, RT-03, B-01, B-02, B-03, B-04, B-05, B-06, B-07, B-08, B-09, C-01, C-02, C-03, C-04, C-06, C-09, C-11, D-02, D-03, D-05, D-06, E-03, E-05, F-02, F-03, G-01, H-01, H-06, RT-01 (2026-12-05…2026-12-06); P-01, Q-01, R-00 (2026-12-07). Trạng thái chi tiết: [[trang-thai-code]].

**Đường găng tới M2**: N-09 → A-01 → A-04 → A-05 → C-01 → C-03 → C-04 → E-01 → E-03 → E-10 → E-11 → H-02 → H-03 → S-01 → K-01 → K-03.

## Giai đoạn 2 và 3 (chưa chia nhỏ)
Sẽ chia thành hạng mục <4 giờ khi MVP chạy ổn tại chi nhánh đầu tiên:
- **Giai đoạn 2**: sao chép chi nhánh (B, D, E), in phiếu bếp nhiệt (K), menu 2 ngôn ngữ (C, F), báo cáo so sánh chi nhánh đầy đủ (R-10).
- **Giai đoạn 3**: combo & khuyến mãi theo giờ/chi nhánh (C, E, H), tích điểm khách hàng (cần định danh khách — ngoài mô hình hiện tại), mang đi/đặt trước (cần luồng đơn không gắn bàn).

## Trạng thái hiện tại
Xem [[trang-thai-code]] — tại 2026-12-05, cả `app/be` và `app/fe` mới ở dạng scaffold, **chưa có hạng mục nào được đánh dấu 🚧 hoặc ✅** trong `docs/lo-trinh.md`. Chưa bắt đầu Đợt 0.

## Liên quan
Toàn bộ page nghiệp vụ (mỗi page trỏ về mã hạng mục/làn tương ứng) · [[trang-thai-code]] · [[mo-hinh-du-lieu]] (các bảng, nhóm theo làn)

Cập nhật 2026-12-19: xong thêm RT-07, R-06, P-02.
Cập nhật 2026-12-20: xong thêm R-07, P-04.
Cập nhật 2026-12-21: xong thêm RT-08.
