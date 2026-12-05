# Kế hoạch triển khai: Middleware kiểm vai trò

**Mã PBI**: A-04
**Liên kết spec**: .specify/specs/A-04/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: Rust 1.99 (`app/be`)
- Framework: Laravel for Rust 0.1.6 — `#[middleware]` có tham số sau `next` (docs `middleware.md` mục "Middleware parameters"), `Auth<User>`.
- Lưu trữ dữ liệu: MySQL, dùng cột `users.role` sẵn có; không migration.
- Kiểm thử: `cargo test` (MySQL thật, `.refresh_database()`), test unit trong module + test tích hợp `tests/roles.rs`.
- Ràng buộc: lỗi theo quy ước N-12 (`ApiError`, `{code, message}`); route cần đăng nhập nằm ở nhóm `web` (A-01, không có session ở `/api`).

## Kiểm tra theo hiến pháp dự án (trước thiết kế)

Không có `.specify/memory/constitution.md`; đối chiếu `CLAUDE.md` gốc và `app/be/CLAUDE.md`.

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Vai trò owner/manager/staff/kitchen, khách không đăng nhập | ✅ | Enum đúng 4 vai trò |
| Không multi-tenant | ✅ | Không thêm cột |
| Lỗi JSON `{code,message}` tiếng Việt | ✅ | Dùng `ApiError::forbidden` |
| fmt/clippy/test qua trước khi xong | ✅ | Bước kiểm tra cuối |

## Giai đoạn 0 — Nghiên cứu

Xem `research.md`.

## Giai đoạn 1 — Thiết kế

- `src/http/middleware/roles.rs`:
  - `enum Role { Owner, Manager, Staff, Kitchen }` + `Role::parse(&str) -> Option<Role>`.
  - `#[middleware] pub async fn require_roles(auth: Auth<User>, request, next, roles: &'static [Role])`: chưa đăng nhập → 401; vai trò lạ hoặc không trong danh sách → 403 `forbidden` "Bạn không có quyền thực hiện thao tác này."; còn lại `next.run`.
  - Hằng nhóm dùng chung: `OWNER`, `MANAGEMENT` (owner+manager), `SERVICE` (owner+manager+staff), `KITCHEN` (owner+manager+kitchen), `STAFF_ANY` (cả 4).
  - Hàm `allows(role: &str, roles: &[Role]) -> bool` thuần để test unit.
- Áp dụng: `routes/web.rs` gói `/uploads/*` trong `route.middleware(require_roles(MANAGEMENT)).group(..)`.
- Không có data-model/contract mới (không đổi API ngoài 403 cho staff/kitchen ở uploads). Kịch bản chạy thử: `quickstart.md`.

## Kiểm tra theo hiến pháp dự án (sau thiết kế)

Không đổi so với trước thiết kế — ✅.

## Cấu trúc dự án dự kiến

```
app/be/src/http/middleware/mod.rs     (khai báo module roles)
app/be/src/http/middleware/roles.rs   (mới)
app/be/src/routes/web.rs              (gắn MANAGEMENT cho /uploads/*)
app/be/tests/roles.rs                 (mới: owner/manager OK, staff/kitchen 403, khách 401, khóa giữa phiên 401; vai trò lạ 403 ở unit test)
docs/yeu-cau-phi-chuc-nang.md         (ghi cách khai báo vai trò, uploads chỉ owner+manager)
```

## Rủi ro & ngoại lệ có lý do

- Framework beta: cú pháp tham số middleware có thể khác tài liệu → kiểm bằng build sớm.
- Uploads đổi hành vi (staff/kitchen bị 403) — chủ đích theo spec FR-006; test uploads cũ dùng owner nên không vỡ.
