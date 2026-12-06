# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

# Sora Restaurant

App web thực đơn QR cho **chuỗi quán của chính chủ dự án** (không phải SaaS): khách quét QR tại bàn để xem menu và gọi món; nhân viên xác nhận, bếp làm món; chủ chuỗi quản lý menu, giá, chi nhánh và xem doanh thu.

Trả lời và viết tài liệu, comment, commit message bằng **tiếng Việt**.

## Tài liệu — đọc trước khi làm

**Trước khi bắt đầu một task cần hiểu sâu nghiệp vụ, kiến trúc hoặc lộ trình** (không chỉ sửa 1 dòng nhỏ): đọc `wiki/index.md` trước để biết page nào liên quan, rồi đọc page đó trong `wiki/` (tổ chức theo thư mục `nghiep-vu/`, `cong-nghe/`, `lo-trinh/`, `prototype/`). Wiki là tri thức đã biên soạn từ `docs/`, `prototype/` và trạng thái code thật — đọc nhanh hơn và có cross-reference, nhưng `docs/*.md` vẫn là nguồn thẩm quyền cao nhất khi có mâu thuẫn. Khi thay đổi nghiệp vụ hoặc công nghệ, cập nhật `docs/` cho khớp, rồi dùng skill `sora-wiki` để cập nhật wiki theo.

## Quyết định đã chốt (không tự ý đổi)

- **Không có thanh toán**: không thu tiền, không QR chuyển khoản, không phí phục vụ/VAT, không hóa đơn điện tử. Phiên bàn chỉ có `open → closed` (nhân viên đóng bàn khi khách về).
- **Đa chi nhánh, một thương hiệu**: menu chung do Owner quản lý; mỗi chi nhánh ghi đè giá, trạng thái, bật/tắt bán, khung giờ. Giá hiệu lực = giá chi nhánh nếu có, không thì giá chung.
- **Không multi-tenant**: không cột tenant; thông tin thương hiệu là 1 bản ghi (`brand_settings`). Dữ liệu vận hành gắn `branch_id`.
- **Món riêng chi nhánh**: Manager đề xuất, **Owner duyệt** mới lên menu (draft → pending → approved / rejected kèm lý do). Sửa tên/giá/ảnh/mô tả món đã duyệt cũng phải duyệt lại.
- **Mặc định nhân viên xác nhận đơn** trước khi xuống bếp (`branches.auto_confirm = false`).
- Vai trò: `owner`, `manager` (1 hoặc nhiều chi nhánh), `staff`, `kitchen`; khách không đăng nhập.
- Giá luôn tính lại ở server khi gửi đơn; đơn lưu snapshot tên/giá. Tiền là **số nguyên VNĐ**.
- "Doanh thu" = giá trị món đã phục vụ của các bàn đã đóng.

## Cấu trúc repo

```
docs/         Nghiệp vụ và yêu cầu phi chức năng
prototype/    Prototype HTML
app/be/       Backend API — Laravel for Rust 0.1.6 (xem app/be/CLAUDE.md)
app/fe/       Frontend — Vue 3 (create-vue) + shadcn-vue (xem app/fe/CLAUDE.md)
```

## Tự động hóa trình duyệt

Dùng `agent-browser` cho tự động hóa trình duyệt. Trước lần dùng đầu tiên, chạy `agent-browser skills get core` và làm theo hướng dẫn.
