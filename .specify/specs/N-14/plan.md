# Kế hoạch triển khai: Định dạng tiền VNĐ, giờ, ngày dùng chung

**Mã PBI**: N-14
**Liên kết spec**: .specify/specs/N-14/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: TypeScript, Vue 3 (app/fe)
- Thư viện: không thêm phụ thuộc; dùng `Intl.DateTimeFormat` với `timeZone: 'Asia/Ho_Chi_Minh'`, tự ghép chuỗi tiền (tránh phụ thuộc ICU/locale của môi trường chạy)
- Lưu trữ: không
- Kiểm thử: Vitest (`npm run test:unit`)
- Ràng buộc: tiền là số nguyên VNĐ (CLAUDE.md gốc)

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; đối chiếu CLAUDE.md: tiền số nguyên VNĐ ✅, comment tiếng Việt ✅, không đụng nghiệp vụ đã chốt ✅.

## Giai đoạn 0 — Kết quả nghiên cứu

- **Quyết định**: ghép chuỗi tiền thủ công (làm tròn, nhóm 3 chữ số bằng regex, hậu tố " đ"). **Lý do**: `Intl.NumberFormat('vi-VN')` phụ thuộc ICU và có thể dùng "₫"/khoảng trắng không ngắt. **Khác**: Intl với currency VND (không khớp tiêu chí "45.000 đ").
- **Quyết định**: ngày giờ dùng `Intl.DateTimeFormat('en-GB', { timeZone: 'Asia/Ho_Chi_Minh', hourCycle: 'h23' })` + `formatToParts`. **Lý do**: đúng múi giờ bất kể máy khách; không thêm thư viện.

## Giai đoạn 1 — Thiết kế

API trong `app/fe/src/lib/format.ts`: `formatVnd(n)`, `formatTime(v)`, `formatDate(v)`, `formatDateTime(v)`, `formatTimeRange(from, to)`, `formatSellFrom(from)`. Đầu vào rỗng/sai → "—".

## Cấu trúc dự án dự kiến

- `app/fe/src/lib/format.ts` (mới)
- `app/fe/src/__tests__/format.spec.ts` (mới)

## Rủi ro & ngoại lệ có lý do

Không có ngoại lệ. Rủi ro: môi trường thiếu dữ liệu múi giờ ICU (Node bản đầy đủ có sẵn).
