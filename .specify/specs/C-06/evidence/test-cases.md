# Ca kiểm thử: C-06 Danh sách món của menu chung

Chạy: `cd app/fe && npx vitest run src/__tests__/menu-items.spec.ts src/__tests__/menu-item-list-view.spec.ts`

| Task | Ca kiểm thử | Đầu vào | Kết quả mong đợi | Kết quả | Kịch bản spec |
|------|-------------|---------|------------------|---------|---------------|
| T002 | Ghép query bỏ bộ lọc trống | `{}`, `null`, q khoảng trắng | Chuỗi rỗng | PASS | FR-004 |
| T002 | Ghép query đủ bộ lọc, cắt q | category 3, sold_out, `  phở ` | `?category_id=3&status=sold_out&q=ph%E1%BB%9F` | PASS | FR-004, FR-005 |
| T002 | category_id = 0 không bị coi là trống | `{category_id: 0}` | `?category_id=0` | PASS | Biên |
| T002 | Nhãn trạng thái và trạm | on_sale/sold_out/hidden, kitchen/bar/counter | Đang bán/Tạm hết/Ẩn, Bếp/Bar/Quầy | PASS | FR-006 |
| T006 | Hiển thị dòng món | 2 món | Tên, danh mục · trạm, giá "55.000 đ", trạng thái | PASS | 1, FR-006 |
| T006 | Giá gốc gạch ngang | compare 70.000 | `<s>` hiện 70.000 đ | PASS | FR-006 |
| T006 | Lọc danh mục | chọn danh mục 2 | Gọi API với `category_id: 2` | PASS | 2, FR-002 |
| T006 | Lọc trạng thái + tìm kết hợp | sold_out, `  phở ` | Gọi API với `status: 'sold_out'`, `q: '  phở '` (cắt ở lib) | PASS | 3, 4, 5, FR-005 |
| T006 | Không khớp bộ lọc | q = zzz → [] | Thông báo khớp bộ lọc + nút Xóa bộ lọc; bấm nút tải lại đầy đủ | PASS | 6, FR-007 |
| T006 | Menu trống | [] không lọc | "Chưa có món nào." | PASS | 7, FR-007 |
| T006 | Lỗi tải và thử lại | API 500 rồi thành công | Hiện lỗi, giữ chữ đã gõ, thử lại hiện dòng món | PASS | 8, FR-008 |
| T006 | Race khi đổi lọc nhanh | yêu cầu cũ trả sau yêu cầu mới | Chỉ hiện kết quả mới | PASS | plan.md (rủi ro) |

Quyền truy cập (kịch bản 9, FR-009): route `admin-menu-items` có `meta.ownerOnly`, mục "Món ăn" có `ownerOnly`. Chưa có ca test riêng cho việc chặn vai trò khác trên route này; cơ chế guard chung đã được test ở `router.spec.ts` và `admin-layout.spec.ts`, toàn bộ suite xanh (xem test-output.txt).

Ảnh chụp giao diện thật (T009): chưa thực hiện, xem tasks.md.
