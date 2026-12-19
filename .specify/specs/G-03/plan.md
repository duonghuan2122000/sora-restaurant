# Kế hoạch triển khai: Nhân viên xử lý yêu cầu

**Mã PBI**: G-03
**Liên kết spec**: .specify/specs/G-03/spec.md
**Ngày tạo**: 2026-12-19

## Ngữ cảnh kỹ thuật

| Hạng mục | Giá trị |
|---|---|
| Ngôn ngữ / Runtime | Rust (Laravel for Rust 0.1.6) + Vue 3 / TypeScript |
| Framework / Thư viện chính | `laravel::db`, `laravel::auth::Authenticated`, middleware `SERVICE` + `require_branch`; FE Vue Router, Pinia auth store, shadcn-vue Button |
| Lưu trữ dữ liệu | MySQL — dùng bảng `service_requests` đã có từ G-01 (`status`, `handled_by`, `handled_at`) |
| Kiểm thử | BE `cargo test` (file mới `tests/service_request_staff.rs`); FE `vitest` + `vue-tsc` + `oxlint`/`eslint` |
| Nền tảng triển khai | API `/api/branches/{branch}/service-requests...`; màn quản trị `/admin/service-requests` |
| Ràng buộc hiệu năng | Thao tác xử lý dùng transaction + `SELECT ... FOR UPDATE` để tránh race; danh sách 1 truy vấn join |
| Ràng buộc khác | Không đụng `service_requests::create` của G-01; không realtime (RT-11); `--batch` nên không sửa `docs/lo-trinh.md`/`wiki/` |

## Kiểm tra theo hiến pháp dự án (trước thiết kế)

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Nghiệp vụ đã chốt ở CLAUDE.md/docs | ✅ | Chỉ dùng bảng/`status` đã thống nhất ở docs mục 8 |
| Phân quyền theo vai trò + chi nhánh | ✅ | Route nhóm `SERVICE` + `require_branch`, giống S-01/S-07 |
| Ghi người chịu trách nhiệm | ✅ | Ghi `handled_by` + `handled_at` khi tiếp nhận/xử lý xong |
| Không multi-tenant, không thanh toán | ✅ | Không đụng |

## Giai đoạn 0 — Nghiên cứu

Xem chi tiết tại `research.md`. Tóm tắt các quyết định chính:

- **Quyết định**: Thêm 3 route staff trong nhóm `SERVICE`: `GET /branches/{branch}/service-requests`, `POST .../{id}/acknowledge`, `POST .../{id}/resolve`; handler mở rộng trong `service_requests.rs`. **Lý do**: cùng domain G-01, theo mẫu `order-batches/{id}/confirm` của S-01. **Phương án khác**: một route PATCH `{status}` — không chọn vì khó mô tả ràng buộc chuyển trạng thái và lỗi riêng.
- **Quyết định**: Khóa dòng `service_requests` + join `table_sessions` trong transaction khi cập nhật, ghi `handled_by = user.id`, `handled_at = NOW()`. **Lý do**: đảm bảo 2 nhân viên bấm đồng thời chỉ 1 người thắng, không ghi đè người xử lý. **Phương án khác**: `UPDATE ... WHERE status = ...` không khóa — khó phân biệt 404/409 và trả trạng thái.
- **Quyết định**: Sơ đồ bàn giữ nguyên logic S-12 (`calls` đếm `status = 'pending'`), chỉ thêm hiệu ứng nhấp nháy CSS cho trạng thái `call` và tự làm mới 10 giây ở FE. **Lý do**: nhấp nháy dừng khi tiếp nhận đúng giả định spec; không đổi hợp đồng API S-12. **Phương án khác**: đổi `calls` đếm cả `acknowledged` — không chọn vì trái giả định "đã tiếp nhận thì bàn thôi gọi".
- **Quyết định**: Màn FE mới `/admin/service-requests` dùng `app/fe/src/lib/serviceRequests.ts` (mở rộng) + polling 10 giây, chưa dùng Echo. **Lý do**: RT-11 chưa làm, KDS đã có tiền lệ polling; 10 giây đủ nhanh cho quầy. **Phương án khác**: tích hợp vào TableMapView — không chọn vì danh sách dài, cần chỗ hiển thị ghi chú và nút xử lý rõ ràng.

## Giai đoạn 1 — Thiết kế

- **Mô hình dữ liệu**: xem `data-model.md` (không thêm migration; dùng cột sẵn có G-01).
- **Hợp đồng giao diện**: xem `contracts/service-requests.md`.
- **Kịch bản khởi động nhanh**: test tích hợp `app/be/tests/service_request_staff.rs` và `app/fe/src/__tests__/service-requests.spec.ts` đóng vai trò minh họa luồng.

## Kiểm tra theo hiến pháp dự án (sau thiết kế)

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Nghiệp vụ đã chốt | ✅ | Không đổi mô hình dữ liệu, không thêm bảng |
| Phân quyền | ✅ | Bếp và chi nhánh khác bị chặn như các làn S |
| Ghi nhật ký/người xử lý | ✅ | `handled_by`, `handled_at` lưu khi thao tác thành công |
| Phạm vi hạng mục | ✅ | Không làm realtime, không làm hủy yêu cầu |

## Cấu trúc dự án dự kiến

```text
app/be/src/http/handlers/service_requests.rs    (sửa) — thêm list, acknowledge, resolve cho nhân viên
app/be/src/routes/web.rs                        (sửa) — 3 route trong nhóm SERVICE + require_branch
app/be/tests/service_request_staff.rs           (mới)  — test BE
app/fe/src/lib/serviceRequests.ts               (sửa) — kiểu + hàm gọi API staff, nhãn loại/trạng thái
app/fe/src/views/admin/ServiceRequestsView.vue  (mới)  — màn danh sách + tiếp nhận/xử lý xong + polling
app/fe/src/router/admin.ts                      (sửa) — route /admin/service-requests
app/fe/src/lib/admin-nav.ts                     (sửa) — mục "Yêu cầu gọi nhân viên"
app/fe/src/views/admin/TableMapView.vue         (sửa) — nhấp nháy bàn trạng thái call + polling 10 giây
app/fe/src/__tests__/service-requests.spec.ts   (mới)  — test FE
.specify/specs/G-03/evidence/                   (mới)  — testcases.md + ảnh chụp
.specify/specs/G-03/wiki-note.md                (mới)  — ghi chú wiki cho --batch
```

## Rủi ro & ngoại lệ có lý do

- Polling 10 giây tạo tải nhẹ cho BE — chấp nhận được ở quy mô 1 chuỗi quán, sẽ thay bằng realtime ở RT-11.
- Yêu cầu của phiên đã đóng bị ẩn khỏi danh sách và không xử lý được; dọn dữ liệu cũ ngoài phạm vi hạng mục.
- Hiệu ứng nhấp nháy chỉ kiểm chứng được bằng ảnh/CSS, không assert được trong jsdom; test FE kiểm tra trạng thái `call` vẫn hiện đúng.
