# Danh sách Task: B-06

**Mã PBI**: B-06
**Nguồn**: plan.md, spec.md

## Pha 1: Backend
- [x] T001 Quy tắc `clean_opening_hours`/`clean_holidays` + unit test trong `app/be/src/services/branch_hours.rs`
- [x] T002 Test tích hợp `app/be/tests/branch_hours.rs` (lưu/đọc, nhật ký, 422, phân quyền)
- [x] T003 Handler `app/be/src/http/handlers/branch_hours.rs` và route trong `app/be/src/routes/web.rs`

## Pha 2: Frontend
- [x] T004 `app/fe/src/lib/branchHours.ts` (kiểu, kiểm tra, payload, gọi API)
- [x] T005 `app/fe/src/components/admin/BranchHoursDialog.vue` + nút trong `BranchListView.vue`
- [x] T006 Test `app/fe/src/__tests__/branch-hours.spec.ts`

## Pha cuối
- [x] T007 `cargo test`, `npm run build`, `npm run test:unit`, `npm run lint`; lưu log vào `.specify/specs/B-06/evidence/`
- [x] T008 Cập nhật `docs/nghiep-vu.md` mục 4.6, ghi `wiki-note.md`
