# Kế hoạch triển khai: Kiểm chi nhánh được giao

**Mã PBI**: A-05
**Liên kết spec**: .specify/specs/A-05/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: Rust 1.99 (`app/be`)
- Framework: Laravel for Rust 0.1.6 — `#[middleware]`, `Auth<User>`, `Params<T>` (struct theo tên tham số).
- Lưu trữ dữ liệu: MySQL, bảng `branches`, `user_branches` sẵn có (N-08, N-09); không migration.
- Kiểm thử: `cargo test` (MySQL thật, `.refresh_database()`), unit test trong module + test tích hợp `tests/branches_access.rs`.
- Ràng buộc: lỗi theo quy ước N-12 (`ApiError`); route cần đăng nhập nằm ở nhóm `web`; kết hợp với `require_roles` (A-04).

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; đối chiếu `CLAUDE.md` gốc và `app/be/CLAUDE.md`.

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không multi-tenant, dữ liệu vận hành gắn `branch_id` | ✅ | Kiểm theo `branch_id`, không thêm cột |
| Vai trò owner/manager/staff/kitchen | ✅ | Chỉ `owner` (đúng chuỗi) được mọi chi nhánh |
| Lỗi JSON `{code,message}` tiếng Việt | ✅ | `ApiError::forbidden/not_found` |
| fmt/clippy/test qua trước khi xong | ✅ | Bước kiểm tra cuối |

Sau thiết kế: không đổi — ✅.

## Giai đoạn 0 — Kết quả nghiên cứu

Xem `research.md` (đọc tham số bằng `Params<BranchParam>`; Owner 404 / người khác 403; `BranchScope`; endpoint `GET /auth/branches/{branch}`).

## Giai đoạn 1 — Thiết kế

- `src/http/middleware/branches.rs` (mới):
  - `pub async fn branch_access(user: &User, branch_id: i64) -> laravel::Result<()>`: Owner → 404 nếu chi nhánh không tồn tại; khác → 403 nếu không có dòng `user_branches`.
  - `pub enum BranchScope { All, Only(Vec<i64>) }` + `contains`, `pub async fn branch_scope(user) -> Result<BranchScope>`.
  - `#[middleware] pub async fn require_branch(auth, Params(BranchParam{branch}), request, next)`: chưa đăng nhập → 401; gọi `branch_access`; đặt `BranchId(branch)` vào extensions? — không cần, handler tự đọc `Params`.
  - Hàm thuần `is_owner(role)` để unit test.
- `src/http/handlers/auth.rs`: thêm `branch(user, Params(id))` trả `{id, code, name, station}`.
- `src/routes/web.rs`: `route.middleware(require_roles(STAFF_ANY)).middleware(require_branch).group(|r| r.get("/auth/branches/{branch}", auth::branch))`.
- Hợp đồng: `GET /auth/branches/{branch}` → 200 `{id, code, name, station}` | 401 | 403 `forbidden` | 404 `not_found`.
- Kịch bản chạy thử: `quickstart.md`.

## Cấu trúc dự án dự kiến

```
app/be/src/http/middleware/mod.rs        (khai báo module branches)
app/be/src/http/middleware/branches.rs   (mới)
app/be/src/http/handlers/auth.rs         (thêm handler branch)
app/be/src/routes/web.rs                 (route /auth/branches/{branch})
app/be/tests/branches_access.rs          (mới)
docs/yeu-cau-phi-chuc-nang.md            (ghi cách khai báo kiểm chi nhánh)
```

## Rủi ro & ngoại lệ có lý do

- Framework beta: cách nối 2 middleware/`Params` trong middleware có thể khác tài liệu → build sớm; nếu `Params` không đọc được trong middleware thì gọi `branch_access` trong handler.
