# Kế hoạch: E-08

- `app/fe/src/lib/optionSoldOut.ts`: `fetchOptionSoldOut`, `setOptionBranchSoldOut`, set id.
- `SoldOutView.vue`: tải thêm `fetchOptionGroups` + `fetchOptionSoldOut`; thêm khu "Tùy chọn" dưới danh sách món, cùng kiểu công tắc; lọc bằng `query`.
- Quyết định: dùng `fetchOptionGroups` (GET /menu/option-groups) lấy danh sách; cùng nhóm route với /menu/items mà màn E-06 đã dùng cho mọi vai trò. Dùng chung busy/problem với phần món.
- Test: mở rộng `sold-out-view.spec.ts`.
