# Danh sách Task: Nhân viên xử lý yêu cầu

**Mã PBI**: G-03
**Nguồn**: plan.md, spec.md, data-model.md, contracts/service-requests.md, research.md

## Pha 1: Setup

- [x] T001 Tạo thư mục bằng chứng kiểm thử tại .specify/specs/G-03/evidence/

## Pha 2: Foundational

- [x] T002 Rà lại bảng service_requests và hằng trạng thái trong app/be/src/http/handlers/service_requests.rs, dùng lại `OPEN_STATUSES`/`RequestType` cho phần nhân viên (không thêm migration)

## Pha 3: User Story 1 - API nhân viên xử lý yêu cầu (Ưu tiên: P1)

**Mục tiêu**: Nhân viên chi nhánh xem được yêu cầu đang mở và tiếp nhận/xử lý xong; hệ thống ghi `handled_by`/`handled_at`, chặn chi nhánh khác, bếp, phiên đóng và race.
**Tiêu chí kiểm thử độc lập**: Gọi 3 endpoint bằng HTTP test (`tests/service_request_staff.rs`) với dữ liệu chi nhánh/phiên/yêu cầu dựng sẵn.

- [x] T003 [US1] Thêm struct `StaffRequestView` cùng handler `list`, `acknowledge`, `resolve` (helper chung chuyển trạng thái có transaction + `FOR UPDATE`, kiểm tra phiên `open`, ghi `handled_by = user.id`, `handled_at = NOW()`) tại app/be/src/http/handlers/service_requests.rs
- [x] T004 [US1] Đăng ký 3 route GET `/branches/{branch}/service-requests`, POST `.../{id}/acknowledge`, POST `.../{id}/resolve` trong nhóm `SERVICE` + `require_branch` tại app/be/src/routes/web.rs
- [x] T005 [US1] Viết test BE app/be/tests/service_request_staff.rs: danh sách lọc chi nhánh/phiên đóng/thứ tự, tiếp nhận ghi handled_by, xử lý xong từ pending và acknowledged, 409 trạng thái/phiên đóng không ghi đè handled_by, 404 chi nhánh khác, 403 bếp/không được giao, sơ đồ bàn calling → occupied khi tiếp nhận

## Pha 4: User Story 2 - UI nhân viên xem và xử lý yêu cầu (Ưu tiên: P1)

**Mục tiêu**: Màn `/admin/service-requests` liệt kê yêu cầu đang mở của chi nhánh, có nút Tiếp nhận / Xử lý xong, trạng thái rỗng/lỗi, tự làm mới định kỳ.
**Tiêu chí kiểm thử độc lập**: Mount `ServiceRequestsView` với API mock, kiểm tra hiển thị và gọi đúng hàm xử lý; test lib ở `service-requests.spec.ts`.

- [x] T006 [P] [US2] Mở rộng app/fe/src/lib/serviceRequests.ts: thêm kiểu `StaffServiceRequest`, `RequestStatus`, nhãn loại/trạng thái tiếng Việt, hàm `fetchServiceRequests`, `acknowledgeServiceRequest`, `resolveServiceRequest`, `staffRequestError`
- [x] T007 [US2] Tạo màn app/fe/src/views/admin/ServiceRequestsView.vue (chọn chi nhánh, tải danh sách, nút Tiếp nhận/Xử lý xong, trạng thái rỗng/lỗi + thử lại, polling 10 giây), thêm route `/admin/service-requests` ở app/fe/src/router/admin.ts và mục "Yêu cầu gọi nhân viên" ở app/fe/src/lib/admin-nav.ts
- [x] T008 [US2] Viết test FE app/fe/src/__tests__/service-requests.spec.ts: chưa chọn chi nhánh, hiển thị danh sách + ghi chú + nhãn, bấm Tiếp nhận/Xử lý xong cập nhật danh sách, xung đột 409 tải lại, rỗng, lỗi tải

## Pha 5: User Story 3 - Bàn nhấp nháy trên sơ đồ bàn (Ưu tiên: P2)

**Mục tiêu**: Bàn có yêu cầu `pending` ở trạng thái "Gọi nhân viên" nhấp nháy trên `/admin/table-map`, tự cập nhật để thấy thay đổi khi tiếp nhận/xử lý.
**Tiêu chí kiểm thử độc lập**: `table-map.spec.ts` xác nhận bàn `calling` hiển thị trạng thái `call`; kiểm tra CSS keyframes nhấp nháy bằng ảnh chụp giao diện.

- [x] T009 [US3] Thêm keyframes nhấp nháy cho `.sora-map__table--call` và polling 10 giây (silent, dọn interval khi unmount) tại app/fe/src/views/admin/TableMapView.vue
- [x] T010 [P] [US3] Bổ sung test tại app/fe/src/__tests__/table-map.spec.ts: bàn calling có lớp `sora-map__table--call` và trạng thái Gọi nhân viên; các bàn khác không có lớp nhấp nháy

## Pha cuối: Polish & Cross-cutting

- [x] T011 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (BE) và `npx vitest run`, `npm run build`, `npx oxlint .`, `npx eslint .` (FE); ghi `.specify/specs/G-03/evidence/testcases.md` + ảnh `result.png` (agent-browser headless nếu chạy được, ghi lý do nếu không) + `.specify/specs/G-03/wiki-note.md`

## Sơ đồ phụ thuộc

```text
T001 → T002 → US1 (T003–T005) → US2 (T006–T008) → US3 (T009–T010) → T011
```

## Chiến lược triển khai

- MVP đề xuất: User Story 1 + User Story 2 (API + màn danh sách/xử lý yêu cầu).
- Giao hàng tăng dần: BE API + test → lib + màn FE + test → nhấp nháy sơ đồ bàn + test → kiểm tra tổng thể, chụp bằng chứng, ghi wiki-note.
- Cơ hội chạy song song: T006 (lib FE) độc lập với T003–T005 (BE) nếu không cần đợi test BE; T010 song song với T011 chuẩn bị bằng chứng.
