# File test case — D-02 Màn khu vực

## T001/T002 — `src/lib/areas.ts` + `src/__tests__/areas.spec.ts`

| # | Input | Expected | Actual | Kết quả |
|---|-------|----------|--------|---------|
| 1 | `validateArea({name:'Tầng 1'})` | không lỗi | không lỗi | PASS |
| 2 | `validateArea({name:''})` | lỗi `name` | lỗi `name` | PASS |
| 3 | `validateArea({name:'   '})` | lỗi `name` | lỗi `name` | PASS |
| 4 | `validateArea({name:'a'.repeat(61)})` | lỗi `name` | lỗi `name` | PASS |
| 5 | `validateArea({name:'a'.repeat(60)})` | không lỗi | không lỗi | PASS |
| 6 | `buildAreaPayload({name:'  Tầng 1  '})` | `{name:'Tầng 1'}` | `{name:'Tầng 1'}` | PASS |
| 7 | `fetchAreas(2)` trả mảng trực tiếp hoặc `{data:[...]}` | gọi `GET /branches/2/areas`, trả mảng | đúng | PASS |
| 8 | `createArea`/`updateArea`/`reorderAreas`/`deleteArea` | gọi đúng method + đường dẫn + body | đúng | PASS |

Kết quả chạy: 13/13 pass trong `areas.spec.ts` (xem `T002-T004-T006-result.log`).

## T003/T004 — `AreaFormDialog.vue` + `area-form.spec.ts`

| # | Kịch bản | Expected | Actual | Kết quả |
|---|----------|----------|--------|---------|
| 1 | Gửi form tên rỗng | báo lỗi dưới ô, không gọi `createArea` | đúng | PASS |
| 2 | Tên > 60 ký tự | báo lỗi dưới ô | đúng | PASS |
| 3 | Hợp lệ | gọi `createArea(branchId, {name})`, phát `saved` | đúng | PASS |
| 4 | Lỗi 422 trùng tên | lỗi hiện dưới ô `name`, giữ dữ liệu đã nhập | đúng | PASS |
| 5 | Lỗi 403 | thông báo chung `role=alert` | đúng | PASS |
| 6 | Bấm lưu liên tục | chỉ gọi 1 lần, nút khóa khi đang lưu | đúng | PASS |
| 7 | Sửa khu vực có sẵn | nạp sẵn tên, gọi `updateArea(branchId, id, {name})` | đúng | PASS |
| 8 | Bấm Hủy | phát `close` | đúng | PASS |

Kết quả chạy: 8/8 pass trong `area-form.spec.ts`.

## T005/T006 — `AreaListView.vue` + `area-view.spec.ts`

| # | Kịch bản | Expected | Actual | Kết quả |
|---|----------|----------|--------|---------|
| 1 | Chưa chọn chi nhánh (owner nhiều chi nhánh, chưa chọn) | hiện thông báo, không gọi `fetchAreas` | đúng | PASS |
| 2 | Có chi nhánh | gọi `fetchAreas(branchId)`, hiện đúng danh sách theo `sort` | đúng | PASS |
| 3 | Danh sách rỗng | hiện gợi ý thêm khu vực đầu tiên | đúng | PASS |
| 4 | Lỗi tải | thông báo + nút Thử lại hoạt động | đúng | PASS |
| 5 | Thêm khu vực | mở hộp thoại, lưu xong đóng và tải lại | đúng | PASS |
| 6 | Đưa khu vực xuống | gọi `reorderAreas(branchId, [ids mới])`, cập nhật thứ tự hiển thị | đúng | PASS |
| 7 | Reorder lỗi | khôi phục thứ tự cũ, báo lỗi | đúng | PASS |
| 8 | Nút lên ở dòng đầu / xuống ở dòng cuối | bị khóa (`disabled`) | đúng | PASS |
| 9 | Xóa khu vực không còn bàn | xác nhận rồi biến mất khỏi danh sách | đúng | PASS |
| 10 | Xóa khu vực còn bàn (409 `area_not_empty`) | thông báo riêng, khu vực còn nguyên | đúng | PASS |

Kết quả chạy: 9/9 pass trong `area-view.spec.ts` (tổng 3 file mới: 30/30 pass).

## T007/T008 — Route + điều hướng

- Kiểm tra bằng `npm run build` (type-check qua, route `admin-areas` và mục nav "Khu vực" biên dịch không lỗi) và bằng việc toàn bộ 237 test FE hiện có vẫn pass (không phá guard `managementOnly` đã có ở A-10/B-04).

## T009 — Kiểm tra chung dự án

- `npm run build`: qua (xem `T009-build-result.log`).
- `npx vitest run` (toàn bộ): 237/237 pass (xem `T009-test-full-result.log`).
- `npm run lint`: qua, không lỗi (xem `T009-lint-result.log`).
