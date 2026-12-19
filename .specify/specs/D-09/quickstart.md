# Kịch bản kiểm thử nhanh: D-09

**Mã PBI**: D-09

## Backend

```sh
cd app/be
cargo test --test customer_branch_menu
```

- `code` chi nhánh hoạt động → 200, có `branch.code/name`, `categories` đúng món/giá/tình trạng chi nhánh.
- `code` không tồn tại → 404 `invalid_branch_code`.
- Chi nhánh `paused`/`closed` → 409 `branch_unavailable`.
- Không tạo bản ghi `table_sessions` nào.

## Frontend

```sh
cd app/fe
npx vitest run src/__tests__/branch-menu.spec.ts src/__tests__/table-view.spec.ts
```

- Mở `/m/b/sora-q1` → gọi `GET /customer/branches/sora-q1/menu`, hiện tên chi nhánh + món; không có nút gọi món/giỏ hàng/gọi nhân viên; bấm món không mở bảng thêm giỏ.
- `branch_unavailable` → "Quán đang tạm nghỉ"; `invalid_branch_code` → "Mã QR không còn hiệu lực"; `network_error` → nút "Thử lại".
- Ở `/admin/tables` bấm "Tải QR chi nhánh" PNG/SVG → `downloadQr` nhận URL `<origin>/m/b/<mã-chi-nhánh>` và tên `chi-nhanh`.

## Thử tay

1. Chạy BE + FE, đăng nhập Owner ở `/admin/tables`, chọn chi nhánh, bấm tải QR chi nhánh PNG.
2. Mở đường dẫn trong QR (`/m/b/<mã-chi-nhánh>`) trên điện thoại/trình duyệt → xem menu, không thấy giỏ hàng/gọi món.
3. Tạm đóng chi nhánh (B-08) rồi tải lại → thấy "Quán đang tạm nghỉ".
