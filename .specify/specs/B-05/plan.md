# Kế hoạch triển khai: B-05 — is_open + giờ mở cửa tiếp theo

**Mã PBI**: B-05
**Liên kết spec**: .specify/specs/B-05/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Rust / Laravel for Rust 0.1.6; chỉ là logic thuần, không đụng DB, không migration (cột `opening_hours`, `holidays` JSON đã có từ N-08).
- Không có `chrono`/`time` trong Cargo.toml → tự tính ngày dương lịch (thuật toán civil-from-days) để khỏi thêm phụ thuộc. Không cần thêm crate.
- Test: unit test trong module + `tests/opening_hours.rs` (bằng chứng). Không cần MySQL.
- Không có constitution; ràng buộc từ `CLAUDE.md`.

## Kiểm tra theo hiến pháp dự án

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không multi-tenant | ✅ | Chỉ nhận dữ liệu một chi nhánh |
| Chỉ làm đúng B-05 | ✅ | Không API/FE |
| Tiếng Việt cho comment/doc | ✅ | |

## Giai đoạn 0 — Nghiên cứu

Quyết định (không có NEEDS CLARIFICATION): múi giờ cố định UTC+7; thời điểm đầu vào là Unix giây UTC (`i64`) để không phụ thuộc thư viện ngày giờ; định dạng JSON chốt dưới đây.

## Giai đoạn 1 — Thiết kế

Module `src/services/opening_hours.rs`:

- `pub struct BranchSchedule<'a> { status: &'a str, opening_hours: Option<&'a serde_json::Value>, holidays: Option<&'a serde_json::Value> }`.
- `pub fn is_open(branch: &BranchSchedule, at: i64) -> bool`.
- `pub fn next_open(branch: &BranchSchedule, at: i64) -> Option<NextOpen>` với `NextOpen { at: i64 (Unix giây UTC), date: String "YYYY-MM-DD", time: String "HH:MM", weekday: u8 (1=thứ Hai..7=Chủ nhật) }`.
- `pub fn status(branch, at) -> OpenStatus { open, next_open }` (next_open chỉ khi đóng).

Định dạng JSON (hợp đồng cho B-06/F-13):
- `opening_hours`: object khóa `mon,tue,wed,thu,fri,sat,sun`, mỗi khóa là mảng ca `{"open":"HH:MM","close":"HH:MM"}`. `close <= open` coi là qua nửa đêm (close == open bị bỏ qua; `close` "00:00" nghĩa là tới nửa đêm). Khóa thiếu / mảng rỗng = nghỉ cả ngày. Cột NULL hoặc không phải object = mở cả ngày.
- `holidays`: mảng chuỗi `"YYYY-MM-DD"`; phần tử sai định dạng bị bỏ qua.

Thuật toán: đổi `at` sang phút địa phương (+7h). Mở nếu status = `active`, ngày địa phương không nghỉ... chính xác: với ca của ngày D (bắt đầu D, không nghỉ), khoảng mở là [D+open, D+close) (+1 ngày nếu qua nửa đêm). `is_open` kiểm tra ca của ngày hôm nay và hôm trước. `next_open` duyệt 0..=14 ngày, chọn ca bắt đầu sớm nhất > `at` ở ngày không nghỉ. Chưa cấu hình giờ: luôn mở nếu ngày hiện tại không nghỉ; ngày nghỉ → next_open = 00:00 ngày không nghỉ kế tiếp.

Hợp đồng nội bộ ghi trong doc-comment đầu module; không có `contracts/`.

## Cấu trúc file

- `app/be/src/services/opening_hours.rs` (mới), `services/mod.rs`
- `app/be/tests/opening_hours.rs` (mới, bằng chứng)
- Cập nhật docs/nghiep-vu.md (4.6, định dạng JSON), wiki, docs/lo-trinh.md

## Rủi ro

- Tự tính lịch: kiểm thử ngày biên (Tết, năm nhuận 2028-02-29, chuyển tháng/năm).
