# E-12 — Tự mở bán lại đầu ngày mai

Chế độ gọn (không spec/plan/tasks riêng; phạm vi 1 chức năng nhỏ).

## Đã làm
- BE: migration `2026_12_10_000001_..._add_reopen_next_day` (cột `branch_item_overrides.reopen_next_day`).
- BE: `PUT /branches/{b}/sold-out/{item}` nhận `reopen_next_day` (chỉ lưu khi `sold_out=true`); GET trả thêm cờ.
- BE: `src/console/mod.rs` — `reopen_sold_out()` lên lịch `daily_at("17:00")` UTC = 00:00 VN (VN không có DST).
- FE: `SoldOutView.vue` có checkbox "Tự mở bán lại vào đầu ngày mai"; `lib/soldOut.ts` thêm tham số.
- Test: `app/be/tests/sold_out_reopen.rs`, `app/fe/src/__tests__/sold-out-view.spec.ts`.

## Quyết định
- Cờ theo từng (chi nhánh, món), xóa khi job chạy hoặc khi mở bán lại thủ công.
- Checkbox cấp trang (áp dụng cho lần báo hết kế tiếp), không phải theo từng món.
- Scheduler chỉ chạy khi có `schedule:run` mỗi phút ở môi trường triển khai.

## Wiki nên cập nhật
- nghiep-vu (báo hết món nhanh), cong-nghe (scheduler/console), lộ trình E-12 ✅.
