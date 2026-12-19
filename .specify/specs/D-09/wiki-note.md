# Wiki note — D-09: QR chung chi nhánh (chỉ xem menu)

- **Đã làm gì**: thêm API công khai `GET /api/customer/branches/{code}/menu` trả menu hiệu lực của chi nhánh theo mã (không tạo phiên bàn); thêm trang khách `/m/b/<mã-chi-nhánh>` chỉ xem thực đơn (không giỏ hàng/gọi món/gọi nhân viên); thêm nút "Tải QR chi nhánh PNG/SVG" ở màn bàn.
- **File code chính**:
  - `app/be/src/http/handlers/customer_menu.rs` (`branch_menu`, `BranchMenu`), `app/be/src/routes/api/customer.rs`, `app/be/tests/customer_branch_menu.rs`.
  - `app/fe/src/views/customer/BranchMenuView.vue`, `app/fe/src/router/customer.ts`, `app/fe/src/lib/customerMenu.ts` (`BranchMenu`, `fetchBranchMenu`), `app/fe/src/lib/tables.ts` (`branchQrUrl`), `app/fe/src/components/customer/MenuHeader.vue`, `app/fe/src/views/admin/TableListView.vue`.
  - Test: `app/fe/src/__tests__/branch-menu.spec.ts`, `qr.spec.ts`, `table-view.spec.ts`.
- **Quyết định / quy tắc mới**:
  - URL QR chung: `<origin>/m/b/<mã-chi-nhánh>`; QR chỉ chứa mã chi nhánh (menu công khai), không cần token bí mật.
  - API trả `{branch: {id, code, name}, categories}` (cùng `EffectiveItem` / cache `menu_cache::for_branch` với menu khách E-11); lỗi 404 `invalid_branch_code`, 409 `branch_unavailable` (chi nhánh `paused`/`closed`); không ghi DB.
  - FE dùng lại `MenuHeader` (ẩn dòng "Bàn" khi tên bàn rỗng), `CategoryBar`, `MenuItemList` với `:branch-open="false"`, không render `ItemDetailSheet`/`CustomerFooter`; thông báo lỗi "Quán đang tạm nghỉ" / "Mã QR không còn hiệu lực" + nút "Thử lại".
  - Nút tải QR chi nhánh ở `/admin/tables` dùng `downloadQr(..., 'chi-nhanh', 'png'|'svg')` → `qr-chi-nhanh.png|svg`; dùng chi nhánh đang chọn.
  - Cập nhật `docs/nghiep-vu.md` mục 5.
- **Bằng chứng**: `.specify/specs/D-09/evidence/testcases.md`, ảnh `.specify/specs/D-09/evidence/result.png`.
- **Trang wiki nên cập nhật**: `wiki/nghiep-vu/ban-va-qr.md` (QR chung, URL, nút tải), `wiki/nghiep-vu/luong-khach-goi-mon.md` (luồng chỉ xem), `wiki/cong-nghe/quet-qr-mo-phien.md` hoặc trang menu khách (API `GET /api/customer/branches/{code}/menu`), `wiki/lo-trinh/trang-thai-code.md` + `docs/lo-trinh.md` (D-09 ✅, làm ở bước tổng hợp batch).
