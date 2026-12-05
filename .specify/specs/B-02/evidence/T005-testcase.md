# Test case B-02 (T005–T008): Màn thông tin thương hiệu

Chạy: `npx vitest run` trong `app/fe` (jsdom). Kết quả: 18 file, 124 test PASS (có 16 test mới ở `brand.spec.ts` và `brand-view.spec.ts`). `npm run build` và `npm run lint` PASS. Log: `T009-result.log` (chạy lần đầu, trước khi sửa 4 lỗi lint thiếu type-parameter của `vi.fn`; đã sửa và chạy lại, đều PASS).

| # | Input | Expected | Actual |
|---|-------|----------|--------|
| 1 | Mở màn, API trả giá trị | Form hiện tên/màu, xem trước đúng, nút Lưu khóa | PASS |
| 2 | API trả toàn null | Ô trống | PASS |
| 3 | Sửa tên + màu, Lưu | `saveBrand` gọi đúng body, báo "Đã lưu", nút khóa lại | PASS |
| 4 | Chọn màu bằng ô màu | Ô mã đồng bộ | PASS |
| 5 | Tên rỗng, màu "xanh" | Không gọi API, lỗi tiếng Việt dưới ô | PASS |
| 6 | Máy chủ 422 theo trường | Lỗi hiện đúng ô, giữ nội dung, không báo đã lưu | PASS |
| 7 | Lỗi mạng khi lưu | Báo lỗi chung, giữ nội dung, Lưu lại được | PASS |
| 8 | Lỗi khi tải | Báo lỗi, Thử lại tải được | PASS |
| 9 | Xóa logo / thay ảnh bìa rồi Lưu | Body có logo rỗng / URL bìa mới | PASS |
| 10 | Owner mở `/admin/brand` | Vào được | PASS |
| 11 | Manager mở `/admin/brand` | Bị chuyển về `/admin` | PASS |
| 12 | `validateBrand`, `fetchBrand`, `saveBrand` | Đúng luật tên/màu/độ dài; PUT /brand | PASS |

Không chụp ảnh màn hình (môi trường không có trình duyệt dùng được); bằng chứng là log test.
