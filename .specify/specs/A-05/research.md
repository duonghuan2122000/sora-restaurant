# Nghiên cứu: A-05 — Kiểm chi nhánh được giao

## 1. Đọc id chi nhánh trong middleware

- **Quyết định**: middleware `require_branch` nhận `Params<BranchParam>` với `#[derive(Deserialize)] struct BranchParam { branch: i64 }` — đặt trước `request` (docs `middleware.md` "Middleware arguments").
- **Lý do**: `Params<T>` với struct đọc tham số theo tên `{branch}`, nên dùng được cho route có thêm tham số khác (`/branches/{branch}/tables/{table}`); giá trị không phải số → 404 sẵn của framework (`params.rs::parse`).
- **Phương án khác**: `Params<i64>` — chỉ chạy khi route có đúng 1 tham số; tự tách `request.path()` — dễ sai.

## 2. Owner và chi nhánh không tồn tại

- **Quyết định**: Owner → kiểm `branches.id` tồn tại, không có → 404 `not_found` "Không tìm thấy chi nhánh."; vai trò khác → chỉ kiểm `user_branches (user_id, branch_id)`, không có → 403 `forbidden` "Bạn không được giao chi nhánh này.".
- **Lý do**: bảng phân quyền "Owner: mọi chi nhánh"; người không được giao không nên biết chi nhánh có tồn tại hay không. `user_branches.branch_id` có khóa ngoại nên dòng giao luôn trỏ chi nhánh có thật.
- **Phương án khác**: dùng `#[policy]` của framework — policy cần model `Branch` và trả 403 thông báo tiếng Anh mặc định; chưa có model `Branch` (B-03), không đáng thêm ở đây.

## 3. Phạm vi xem cho danh sách

- **Quyết định**: `enum BranchScope { All, Only(Vec<i64>) }` + `branch_scope(&User)`, có `contains(id)`.
- **Lý do**: các API danh sách (A-07, B-03, R-…) cần lọc "Owner tất cả, người khác chi nhánh được giao"; một hàm chung tránh lặp truy vấn.

## 4. Điểm truy cập kiểm thử

- **Quyết định**: `GET /auth/branches/{branch}` (nhóm `web`, `STAFF_ANY` + `require_branch`) trả `{id, code, name, station}`.
- **Lý do**: cần route thật để test tích hợp "staff chi nhánh A đọc chi nhánh B → 403"; endpoint này hữu ích cho A-06 (xác nhận chi nhánh làm việc). Đặt ở nhóm `web` vì cần session (giống `/auth/me`).
- **Phương án khác**: route chỉ dùng trong test — framework không có cách đăng ký route riêng cho test; `GET /branches/{id}` đầy đủ thuộc B-03.
