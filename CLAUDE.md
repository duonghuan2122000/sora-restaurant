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

## Docker trên máy local

Máy phát triển dùng **Kiri** thay cho Docker Desktop. Khi gặp lỗi Docker/daemon (vd. `npipe:////./pipe/docker_engine` không tồn tại), **không cố bật Docker Desktop** — thử thẳng lệnh `docker` / `docker compose` xem có chạy được không (Kiri cung cấp CLI/daemon tương thích); chỉ báo người dùng nếu Kiri chưa được bật.

## Tiết kiệm token khi làm việc

- **`gh api` luôn lọc output**: thêm `--jq '{...các field cần}'` (vd. `{number, html_url}`, `{merged, sha}`), không bao giờ in nguyên JSON đầy đủ của PR/repo vào context.
- **Kiểm tra cấu hình/CI liên quan trước khi quyết định**, đặc biệt khi chọn engine/phiên bản công cụ (vd. `grep` nhanh `.github/workflows/*.yml` trước khi chọn MySQL hay MariaDB) — tránh phải sửa lại, tốn thêm một lượt gọi tool + commit.
- **Không gọi lại skill `/sora-git-commit` cho mỗi commit nhỏ liên tiếp trong cùng phiên**: chỉ cần nạp quy ước (tiếng Việt, không dòng attribution AI, cấu trúc subject/body) một lần; các commit nhỏ tiếp theo trong cùng phiên áp dụng trực tiếp bằng `git commit` qua Bash.
- **Bỏ qua bước chờ + kiểm tra `mergeable_state` trước khi merge** nếu PR chỉ đổi tài liệu/cấu hình (không đụng code) — merge thẳng bằng `gh api -X PUT .../merge`.
- Khi đọc file dài (`docs/lo-trinh.md`, trang wiki) chỉ để tìm/sửa một đoạn nhỏ: `Grep` để định vị trước, chỉ `Read` đúng đoạn (`offset`/`limit`) thay vì đọc cả file.
- `docs/code-map.md` (sinh bởi `/sora-code-map`) **chỉ dùng khi thật sự lạc hướng** — đã thử 2-3 lượt `Glob` dò thư mục/pattern mà chưa tìm ra module liên quan. Không đọc file này mặc định trước mỗi lần tìm; khi đã biết rõ pattern thì `Glob` trực tiếp (vd. `app/be/src/http/handlers/*.rs`) rẻ hơn đọc cả bản đồ. Không dùng để tìm theo nội dung/symbol — việc đó vẫn phải `Grep`.
- **Câu trả lời cho người dùng: ngắn gọn.** Chỉ báo kết quả cuối + việc cần làm tiếp (nếu có); không liệt kê lại các bước đã làm, không dán lại số liệu/JSON đã hiện ra ở tool result, không lặp lại thông tin đã báo ở lượt trước.
