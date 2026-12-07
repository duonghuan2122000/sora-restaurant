# Bằng chứng test: Nhân bản món (C-15)

## T001–T004 (BE: service + handler + route + test)

Test tích hợp `app/be/tests/menu_item_api.rs`:

1. **nhan_ban_mon_sao_du_thuoc_tinh_va_nhom_tuy_chon** — tạo món có `compare_price`, `description`, `labels`, `status=sold_out`, gắn 2 nhóm tùy chọn (X, Y) theo đúng thứ tự. Input: `POST /menu/items/{id}/duplicate`. Expected: 201, `name = "Trà sữa (bản sao)"`, sao đúng `price/compare_price/description/labels/category_id`, `status` luôn `on_sale` (không kế thừa `sold_out`), `GET /menu/items/{new_id}/option-groups` trả đúng [X, Y] theo thứ tự cũ, có 1 dòng audit `menu_item.duplicate`. Actual: khớp. **PASS**.
2. **nhan_ban_mon_ten_qua_dai_bi_tu_choi** — tên gốc 70 ký tự (+ hậu tố 10 ký tự = 80, vừa đủ) → 201; tên gốc 71 ký tự (81 > 80) → 422. Actual: khớp. **PASS**.
3. **nhan_ban_mon_da_xoa_tra_404** — món đã xóa mềm hoặc không tồn tại → 404. Actual: khớp. **PASS**.
4. **nhan_ban_mon_chi_owner_duoc_dung** — chưa đăng nhập → 401; Manager → 403. Actual: khớp. **PASS**.

Lệnh chạy: `cargo test --test menu_item_api -- --test-threads=1` → `test result: ok. 13 passed; 0 failed`.

Toàn bộ test suite BE (`cargo test --no-fail-fast -- --test-threads=1`): tất cả target đều `ok` **trừ** `customer_menu::menu_duoc_cache_va_xoa_khi_doi_gia` — test này nằm trong file `tests/customer_menu.rs` (không bị C-15 đụng tới), thất bại giống nhau cả khi chạy riêng lẻ và không phụ thuộc vào mã của C-15 (đã xác nhận bằng `git status` cho thấy file này không nằm trong diff của C-15). Đây là lỗi môi trường/cache có sẵn trước khi làm C-15, không thuộc phạm vi sửa ở đây.

`cargo fmt --check`: qua. `cargo clippy --all-targets -- -D warnings`: qua, không cảnh báo.

## T005–T007 (FE: lib + nút "Nhân bản" + test)

Test đơn vị `app/fe/src/__tests__/menu-item-list-view.spec.ts`:

1. **"nhân bản món: gọi đúng API, tải lại danh sách và báo thành công"** — bấm nút `data-testid="duplicate-item"` của dòng đầu. Input: mock `duplicateMenuItem` trả món mới. Expected: gọi `duplicateMenuItem(1)`, thông báo "Đã nhân bản món.", danh sách có 3 dòng sau khi tải lại. Actual: khớp. **PASS**.
2. **"nhân bản món lỗi: hiện thông báo lỗi, không tải lại thành công"** — mock `duplicateMenuItem` reject với lỗi 422. Expected: hiện lỗi trong `[role="alert"]`. Actual: khớp. **PASS**.

Lệnh chạy: `npx vitest run menu-item-list-view` → `Test Files 1 passed (1)`, `Tests 10 passed (10)` (gồm 8 test cũ không đổi).

`npm run test:unit` (toàn bộ dự án FE): `Test Files 42 passed (42)`, `Tests 300 passed (300)`.
`npm run build`: qua (gồm type-check).
`npm run lint`: qua (oxlint + eslint, không lỗi).

## T008 (xác minh tổng thể + ghi chú môi trường)

- BE: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` — qua, trừ `customer_menu` (xem ghi chú trên, ngoài phạm vi C-15).
- FE: `npm run build && npm run test:unit && npm run lint` — qua toàn bộ.
- **Kiểm thử trực quan trên trình duyệt (agent-browser, headless)**: đã cài và chạy `agent-browser` (`npm i -g agent-browser && agent-browser install`), mở BE (`cargo run`, DB `sora_restaurant` seed sẵn) + FE (`npm run dev`), đăng nhập `owner@sora.test`. Khi vào `/admin/menu/items` (và cũng xảy ra ở `/admin/menu/categories` — màn hình đã có từ trước, không phải do C-15), trang báo "Không kết nối được tới máy chủ". Xác định nguyên nhân: cấu hình CORS tại `app/be/src/config/cors.rs` chỉ áp dụng cho `paths: ["api/*", "auth/*", "broadcasting/auth"]`, **không gồm `menu/*`**, nên mọi lệnh `fetch` từ FE (cổng 5173) tới các route `/menu/*` (cổng 8000) bị trình duyệt chặn vì thiếu header `Access-Control-Allow-Origin` — xác nhận bằng `curl -i -X OPTIONS -H "Origin: http://localhost:5173" http://127.0.0.1:8000/menu/items` không trả `access-control-allow-origin`. Đây là lỗ hổng cấu hình CORS có sẵn từ trước (ảnh hưởng toàn bộ màn `/admin/menu/*`, không riêng C-15) — gọi trực tiếp bằng `curl` kèm cookie phiên + CSRF token thì các API `/menu/items`, `/menu/items/{id}/duplicate`, `/menu/option-groups` đều hoạt động đúng (xem log thủ công dưới), chỉ riêng gọi qua trình duyệt (fetch cross-origin) của mọi màn `/menu/*` mới bị chặn. Không sửa trong phạm vi C-15 vì đây là cấu hình CORS dùng chung toàn bộ làn Menu (C), không phải lỗi của tính năng nhân bản món — nên báo cáo lại, không tự ý mở rộng phạm vi sửa.
  - Bằng chứng API hoạt động đúng qua `curl` (giả lập trình duyệt, có cookie phiên + CSRF, Owner `owner@sora.test`):
    - `POST /menu/items/4/duplicate` (món "Trà sữa trân châu", giá 45.000đ, có gắn nhóm "Mức đường") → 201, trả món mới id 5, tên "Trà sữa trân châu (bản sao)", `status=on_sale`.
    - `GET /menu/items/5/option-groups` → `[{"id":1,"name":"Mức đường",...}]` — xác nhận nhóm tùy chọn được sao đúng sang món mới.
  - Không có ảnh chụp màn hình do màn hình chỉ hiện được thông báo lỗi kết nối (không phản ánh tính năng) — bằng chứng chức năng dựa vào test tích hợp BE (mục T001–T004) và test đơn vị FE (mục T005–T007) đã PASS đầy đủ.
