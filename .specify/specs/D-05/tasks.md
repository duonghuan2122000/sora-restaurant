# Danh sách việc: Màn bàn + hộp thoại tạo bàn hàng loạt (D-05)

Tham chiếu: `spec.md`, `plan.md`. Mọi task thuộc làn FE (`app/fe/`).

- [X] T001 Viết test cho sinh dãy tên và validate hộp thoại trong `app/fe/src/__tests__/tables.spec.ts` (dãy B01–B20, dãy ngược, > 50 bàn, tiền tố rỗng)
- [X] T002 Tạo `app/fe/src/lib/tables.ts`: kiểu `Table`, `fetchTables`, `bulkCreateTables`, `buildTableNames`, `validateBulkTables`
- [X] T003 Chạy `npx vitest run src/__tests__/tables.spec.ts` trong `app/fe/` cho đến khi qua
- [X] T004 [P] Viết test màn bàn trong `app/fe/src/__tests__/table-view.spec.ts` (nhóm theo khu vực, nhãn "Tắt", mở dialog, hiện `errors.names`, chặn gửi lặp)
- [X] T005 Tạo `app/fe/src/components/admin/TableBulkDialog.vue` theo spec FR-004 đến FR-008
- [X] T006 Tạo `app/fe/src/views/admin/TableListView.vue` (nhóm theo khu vực, trạng thái trống/lỗi/đang tải, nút "Tạo hàng loạt")
- [X] T007 Thêm route `tables` với `meta.managementOnly` trong `app/fe/src/router/admin.ts`
- [X] T008 Chạy `npx vitest run` trong `app/fe/` cho đến khi qua toàn bộ test
- [X] T009 Chạy `npm run build` và `npm run lint` trong `app/fe/`, ghi log vào `.specify/specs/D-05/evidence/build-lint.log` và trích dòng tổng kết
- [X] T010 Chụp bằng chứng test (kết quả vitest) vào `.specify/specs/D-05/evidence/` kèm file ghi test case `.specify/specs/D-05/evidence/test-cases.md`
