# Đặc tả A-14 — Bằng chứng giao diện chọn chi nhánh trên backend thật

**Mã PBI**: A-14
**Hạng mục lộ trình**: A-14
**Phạm vi**: FE (chỉ chụp bằng chứng, không đổi code) · 1 giờ · Phụ thuộc: A-06, A-07 (đều ✅)

## Mục tiêu
Bổ sung bằng chứng cho A-06 (trước đó chỉ chụp với máy chủ giả): ảnh thật ở 390 / 820 / 1280 px cho `/chon-chi-nhanh` và `BranchSwitcher` trên thanh trên admin và KDS, chạy với backend Rust + MySQL + seeder.

## Yêu cầu
- Dựng MySQL, `cargo run -- migrate:fresh --seed`, chạy BE (8000) và FE (5173).
- Tài khoản nhiều chi nhánh: `manager@sora.test` (sora-q1, sora-q3, từ seeder); `kitchen@sora.test` chỉ có sora-q1 trong seeder nên gán thêm sora-q3 bằng SQL cục bộ (không đổi seeder) để thấy bộ chọn ở KDS.
- Lưu ảnh ở `.specify/specs/A-06/evidence/`; ghi lỗi phát hiện vào `.specify/specs/A-14/evidence/loi-phat-hien.md`.
- Không sửa code ứng dụng; lỗi chỉ ghi nhận.

## Tiêu chí xong
Đủ ảnh 3 độ rộng cho 3 bề mặt; có ghi chú lỗi; không bịa ảnh.
