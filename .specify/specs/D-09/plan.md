# Kế hoạch triển khai: QR chung chi nhánh (chỉ xem menu)

**Mã PBI**: D-09
**Liên kết spec**: .specify/specs/D-09/spec.md
**Ngày tạo**: 2026-12-19

## Ngữ cảnh kỹ thuật

| Hạng mục | Giá trị |
|---|---|
| Ngôn ngữ / Runtime | Rust (Laravel for Rust 0.1.6) cho BE; Vue 3 + TypeScript cho FE |
| Framework / Thư viện chính | Handler `customer_menu` + `menu_cache`; Vue Router bề mặt khách; `qrcode`/`lib/qr.ts` sẵn có |
| Lưu trữ dữ liệu | MySQL — đọc `branches`, `menu_items`, `branch_item_overrides`, `categories`; dùng cache menu sẵn có |
| Kiểm thử | `cargo test` (BE, MySQL 8 thật); Vitest + `npm run build` + `npm run lint` (FE) |
| Nền tảng triển khai | Không đổi hạ tầng |
| Ràng buộc khác | Không thêm migration, không thêm dependency; không đụng `docs/lo-trinh.md`/`wiki/` (`--batch`) |

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; đối chiếu quyết định đã chốt trong `CLAUDE.md`: không thanh toán, không multi-tenant, giá tính ở server — kế hoạch chỉ đọc dữ liệu, không thêm bảng/cột, không vi phạm.

## Giai đoạn 0 — Kết quả nghiên cứu

Xem `research.md`. Tóm tắt: QR chung dùng URL `/m/b/<mã-chi-nhánh>`; BE thêm `GET /api/customer/branches/{code}/menu` trả `{branch, categories}` dùng chung cache menu; chi nhánh không tồn tại → 404 `invalid_branch_code`, không hoạt động → 409 `branch_unavailable`; FE dùng lại component menu khách ở chế độ chỉ xem và thêm nút tải QR chi nhánh ở màn bàn.

## Giai đoạn 1 — Thiết kế

- **Mô hình dữ liệu**: không thêm bảng/cột; chỉ đọc.
- **Hợp đồng giao diện**: xem `contracts/branch-menu.md`.
- **Kịch bản khởi động nhanh**: xem `quickstart.md`.

## Cấu trúc dự án dự kiến

```text
app/be/src/http/handlers/customer_menu.rs   (thêm branch_menu + struct BranchMenu)
app/be/src/routes/api/customer.rs           (thêm route GET /customer/branches/{code}/menu)
app/be/tests/customer_branch_menu.rs        (mới: test hợp đồng)
app/fe/src/router/customer.ts               (thêm route b/:branchCode)
app/fe/src/lib/customerMenu.ts              (thêm type BranchMenu + fetchBranchMenu)
app/fe/src/lib/tables.ts                    (thêm branchQrUrl)
app/fe/src/views/customer/BranchMenuView.vue (mới: menu chỉ xem)
app/fe/src/components/customer/MenuHeader.vue (ẩn dòng bàn khi không có tên bàn)
app/fe/src/views/admin/TableListView.vue    (nút tải QR chi nhánh PNG/SVG)
app/fe/src/__tests__/branch-menu.spec.ts    (mới: test view/service)
app/fe/src/__tests__/qr.spec.ts, table-view.spec.ts (bổ sung test)
```

## Rủi ro & ngoại lệ có lý do

- Menu khách ở FE (luồng bàn) vẫn dùng dữ liệu giả; D-09 chỉ nối API thật cho trang QR chung (BE+FE). Không refactor luồng bàn để giữ phạm vi.
- `MenuHeader` yêu cầu `table.name`; xử lý bằng ẩn dòng bàn khi tên rỗng thay vì đổi kiểu dữ liệu sâu.
- `branch_unavailable` đã có bảng thông báo ở `stores/customerSession.ts`; trang QR chung dùng cùng thông điệp để nhất quán F-03.
