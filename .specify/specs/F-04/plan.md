# Kế hoạch: F-04

- File mới `app/fe/src/lib/customerMenu.ts`:
  - `interface MenuItem { id: number; category_id: number; name: string; price: number; compare_price: number | null; station: string; sold_out: boolean }`
  - `interface MenuCategory { id: number; name: string; items: MenuItem[] }`
  - `interface CustomerMenu { categories: MenuCategory[] }` (bọc đúng hình dạng JSON response của E-11: `{categories:[...]}`).
  - `export const fakeCustomerMenu: CustomerMenu` — dữ liệu tĩnh, ≥ 2 danh mục, ≥ 1 món `sold_out: true`, có món có `compare_price` và món `compare_price: null`.
- Không gọi API, không sửa router/view (ngoài phạm vi F-04, theo spec).
- Test unit `app/fe/src/__tests__/customer-menu.spec.ts`: kiểm tra số danh mục ≥ 2, có ít nhất 1 món `sold_out`, có cả hai trường hợp `compare_price` (số và `null`).
- Rủi ro: lệch hợp đồng E-11 nếu BE đổi JSON — đã chốt (✅ E-11), không có BR liên quan trực tiếp (F-04 chỉ phản chiếu hợp đồng, không thêm logic nghiệp vụ).
- Bằng chứng: log `npm run test:unit` (lọc đúng test mới) lưu vào `.specify/specs/F-04/evidence/test.log` (đã dọn).
