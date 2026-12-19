# Bằng chứng kiểm thử — C-08: Gắn ảnh vào món (form + lưu)

Ngày chạy: 2026-12-19. Môi trường: Windows, Rust 1.97.1, Node 24, MySQL 8.4.13 (container `mysql:8` cổng 13306).
Lưu ý môi trường: `app/be/.env.testing` trỏ `mysql://root:password@127.0.0.1:13306/sora_restaurant_test` (không track git); build dùng `--config 'build.build-dir=...'` để tách khỏi build-dir dùng chung giữa các worktree.

## Test case

| Mã | Task | Tên | Đầu vào | Kỳ vọng | Thực tế | Kết quả |
| --- | --- | --- | --- | --- | --- | --- |
| TC-BE-01 | T002 | `services::menu_items::tests::duong_dan_anh_hop_le` | chuỗi rỗng/khoảng trắng; `" https://... "`; `http://localhost:3900/...`; `javascript:alert(1)`; `/uploads/a.webp`; URL 501 ký tự | rỗng → `None`; http(s) được cắt khoảng trắng → `Some`; còn lại lỗi | Đúng như kỳ vọng | PASS |
| TC-BE-02 | T005 | `menu_item_api::gan_anh_cho_mon` — tạo món không gửi ảnh | POST `/menu/items` không có `image_url` | 201, `image_url = null` | 201, `image_url = null` | PASS |
| TC-BE-03 | T005 | tạo món có ảnh (có khoảng trắng thừa) | POST `image_url = " https://cdn.sora.test/.../123e....webp "` | 201, `image_url` đã cắt khoảng trắng | 201, đúng URL | PASS |
| TC-BE-04 | T005 | PUT sửa trường khác không gửi `image_url` | PUT `{"price": 60000}` | 200, giữ nguyên ảnh cũ | 200, giữ nguyên ảnh cũ | PASS |
| TC-BE-05 | T005 | PUT thay ảnh mới + GET `/menu/items/{id}` | PUT `image_url = "http://localhost:3900/.../abc.webp"`; GET một món | 200, ảnh mới được trả về | 200, ảnh mới | PASS |
| TC-BE-06 | T005 | PUT URL sai | `javascript:alert(1)`, `/uploads/item/a.webp`, URL 501 ký tự, số `123` | 422, dữ liệu không đổi (PUT `{}` sau đó vẫn giữ ảnh cũ) | Đúng như kỳ vọng | PASS |
| TC-BE-07 | T005 | PUT xóa ảnh | `{"image_url": null}`; rồi đặt lại rồi `{"image_url": "  "}` | 200, `image_url = null` | 200, `image_url = null` | PASS |
| TC-BE-08 | T005 | Nhân bản món giữ ảnh | POST `/menu/items/{id}/duplicate` | 201, `image_url` = ảnh món gốc | 201, giữ ảnh | PASS |
| TC-BE-09 | T005 | `effective_menu::tra_anh_mon_trong_menu_hieu_luc` | 1 món có `image_url`, 1 món không ảnh; `for_branch` | món có ảnh trả URL, món không ảnh trả `None` | Đúng như kỳ vọng | PASS |
| TC-BE-10 | T004 | Menu khách `customer_menu::menu_duoc_cache_va_xoa_khi_doi_gia` (hồi quy) | GET `/api/customer/sessions/{token}/menu` + cache | Không lỗi tuần tự hóa/ghi cache khi `EffectiveItem` có `image_url` | PASS | PASS |
| TC-FE-01 | T006/T008 | `validateMenuItem` ảnh | URL https hợp lệ; `/uploads/a.webp`; `javascript:alert(1)`; `https://x.test/` + 500 ký tự | hợp lệ → không lỗi; còn lại báo lỗi `image_url` | Đúng như kỳ vọng | PASS |
| TC-FE-02 | T006/T008 | `buildMenuItemPayload` ảnh | `"  https://cdn.sora.test/a.webp "`; `"  "` | URL được cắt khoảng trắng; rỗng → `null` | Đúng như kỳ vọng | PASS |
| TC-FE-03 | T007/T008 | Form sửa món: chọn ảnh qua `ImageUploader` rồi lưu | stub `ImageUploader` nhận `modelValue` = ảnh cũ, phát `update:modelValue` = URL mới; submit | Stub nhận ảnh cũ; `updateMenuItem` được gọi với `image_url` mới | `updateMock` được gọi với `image_url: 'https://cdn.sora.test/moi.webp'` | PASS |
| TC-FE-04 | T008 | Lỗi 422 ở trường `image_url` | API trả 422 `errors.image_url` | Thông báo lỗi hiện dưới ô ảnh | Hiện `"Đường dẫn ảnh phải là URL http:// hoặc https://."` | PASS |
| TC-FE-05 | T006 | Danh sách món (hồi quy) `menu-item-list-view.spec.ts` | Dữ liệu `MenuItem` có `image_url: null` | Render danh sách bình thường | 18 test file list view đều qua | PASS |

## Ảnh giao diện

Không chụp được `evidence/result.png`: lệnh `agent-browser` không có trên máy này (`agent-browser: command not found`). Phần giao diện được kiểm bằng test component Vitest ở trên (TC-FE-03, TC-FE-04, TC-FE-05).

## Kết quả chạy

### Backend

```
cargo fmt --check            → OK (không diff)
cargo clippy --all-targets -- -D warnings → Finished (không cảnh báo)
cargo test                   → toàn bộ test qua, không FAILED
```

Đuôi kết quả các bộ test liên quan:

```
Running tests\effective_menu.rs
running 3 tests
test danh_muc_an_thi_bo_mon ... ok
test menu_hieu_luc_ap_dung_ghi_de ... ok
test tra_anh_mon_trong_menu_hieu_luc ... ok
test result: ok. 3 passed; 0 failed

Running tests\menu_item_api.rs
running 14 tests
test gan_anh_cho_mon ... ok
... (13 test cũ) ... ok
test result: ok. 14 passed; 0 failed

Running tests\customer_menu.rs
test menu_duoc_cache_va_xoa_khi_doi_gia ... ok
test result: ok. 1 passed; 0 failed
```

### Frontend

```
npx vitest run
 Test Files  73 passed (73)
      Tests  443 passed (443)

npm run type-check   → OK (vue-tsc --build không lỗi)
npm run lint         → OK (oxlint + eslint --fix không lỗi)
npm run build-only   → ✓ built in 1.30s
```
