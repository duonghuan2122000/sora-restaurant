---
title: Vai trò & phân quyền
date: 2026-12-05
tags: [nghiep-vu, phan-quyen]
sources: [docs/nghiep-vu.md#2-vai-trò--phân-quyền]
---

# Vai trò & phân quyền

5 vai trò, phân quyền theo phạm vi thương hiệu hoặc chi nhánh. Khách không đăng nhập; mọi vai trò nội bộ đăng nhập bằng số điện thoại/email + mật khẩu.

| Vai trò | Phạm vi | Được làm | Không được làm |
| --- | --- | --- | --- |
| **Owner** (Chủ chuỗi) | Mọi chi nhánh | Toàn quyền: tạo/đóng chi nhánh, menu chung, giá chung và giá chi nhánh, **duyệt món riêng chi nhánh**, bàn, QR, nhân viên, cài đặt, báo cáo tổng hợp | — |
| **Manager** (Quản lý chi nhánh) | 1 hoặc nhiều chi nhánh được giao | Giá & tình trạng món tại chi nhánh, **đề xuất món riêng** (chỉ lên menu sau khi Owner duyệt), bàn & QR, nhân viên chi nhánh, xử lý đơn, hủy món, báo cáo chi nhánh | Sửa menu chung, tự đưa món mới lên menu, xem chi nhánh khác, cài đặt chuỗi |
| **Staff** (Nhân viên phục vụ) | 1 chi nhánh | Xem & xác nhận đơn, phục vụ, nhận gọi nhân viên, đóng bàn, báo hết món | Sửa giá, sửa menu, xem báo cáo |
| **Kitchen** (Bếp/Bar) | 1 chi nhánh, 1 trạm | Xem món cần làm theo trạm, đổi trạng thái món (đang làm → xong), báo hết món | Mọi thứ khác |
| **Guest** (Khách) | Bàn đã quét | Xem menu chi nhánh đó, gọi món cho bàn đã quét, xem đơn của bàn, gọi nhân viên | Xem bàn khác, sửa đơn đã được bếp nhận |

## Ghi chú vận hành
- Nhân viên và bếp làm việc tại **1 chi nhánh mỗi lần đăng nhập** (chọn chi nhánh nếu được giao nhiều) — bảng `user_branches` ghi quan hệ này, cột `station` dùng cho vai trò bếp.
- Mọi thao tác sửa giá, hủy món, đóng bàn đều ghi `audit_logs` (ai, chi nhánh nào, lúc nào, giá trị cũ → mới).
- Đăng nhập bằng số điện thoại hoặc email cùng mật khẩu. Tài khoản bị tắt (`active = false`) không đăng nhập được, và phiên đang có cũng bị đăng xuất ở yêu cầu kế tiếp; lỗi trả chung một thông báo để không lộ tài khoản có tồn tại hay không (A-01, chi tiết [[dang-nhap-va-phien]]).
- Backend chặn theo vai trò bằng khai báo ở nhóm route (A-04, [[kiem-vai-tro]]): chưa đăng nhập → 401, sai vai trò → 403 `forbidden`. Chi nhánh không được giao → 403 (A-05, [[kiem-chi-nhanh]]); Owner mọi chi nhánh.
- Manager chỉ tạo được staff/kitchen cho chi nhánh mình (xem hạng mục A-08 trong [[lo-trinh-trien-khai]]).

## Liên quan
[[mon-rieng-va-duyet]] (Owner duyệt, Manager đề xuất) · [[xu-ly-don-va-kds]] (Staff xác nhận, Kitchen làm món) · [[mo-hinh-du-lieu]] (bảng `users`, `user_branches`) · [[bao-cao]] (Owner xem tổng hợp, Manager chỉ xem chi nhánh mình)
