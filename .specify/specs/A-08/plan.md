# Kế hoạch triển khai: Quy tắc Manager và trạm bếp

**Mã PBI**: A-08
**Liên kết spec**: .specify/specs/A-08/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Rust 1.99, Laravel for Rust 0.1.6 (`app/be`), MySQL; mở rộng `app/be/src/http/handlers/users.rs` của A-07; không migration (cột `user_branches.station` đã có).
- Kiểm thử: `cargo test`, tích hợp tại `app/be/tests/staff_accounts.rs`.

## Kiểm tra theo hiến pháp dự án

Đối chiếu `CLAUDE.md`: không đổi quyết định đã chốt — đạt.

## Thiết kế

- `stations: Vec<{branch_id, station}>` (store) / `Sometimes<Vec<..>>` (update); hằng `STATIONS`.
- Hàm thuần `validate_kitchen` để unit test; áp trạm sau `replace_branches` bằng `UPDATE user_branches SET station`.
- Trạm chỉ cho `kitchen`; Kitchen đúng 1 chi nhánh + trạm khi tạo/đổi vai trò/đổi chi nhánh/gửi trạm; trạm ngoài phạm vi Manager → 403; trạm cho chi nhánh không được giao → 422; đổi sang vai trò khác xóa trạm; đổi chi nhánh không giữ trạm cũ.
- Audit snapshot thêm trạm.

## Cấu trúc

```
app/be/src/http/handlers/users.rs
app/be/tests/staff_accounts.rs
docs/yeu-cau-phi-chuc-nang.md
```

## Rủi ro

- Giải mã mảng object lồng trong `#[laravel::input]`: nếu không được, dùng struct `Deserialize` riêng.
