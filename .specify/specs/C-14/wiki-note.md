# C-14 — Kéo thả sắp thứ tự (FE)

Đã làm: tay cầm kéo thả ở `/admin/menu/categories` và `/admin/menu/items` (chỉ khi lọc đúng một danh mục, không lọc trạng thái/tìm kiếm). Thả xong gọi API C-13 (`POST /menu/categories/reorder`, `POST /menu/items/reorder`); lỗi thì hoàn tác và báo.

File chính: `app/fe/src/lib/dragSort.ts` (Pointer Events, không thêm thư viện; `moveAt`, `useDragSort` có phím mũi tên), `lib/categories.ts` (`reorderCategories`), `lib/menuItems.ts` (`reorderMenuItems`), hai view danh sách, test `__tests__/dragSort.spec.ts`.

Quyết định: tự viết bằng Pointer Events thay vì thêm sortablejs; tay cầm `touch-action: none`, nút ≥ 44px cho cảm ứng. Chưa tự cuộn khi kéo sát mép.

Wiki nên cập nhật: trang FE màn danh mục/món, lộ trình C-14.
Bằng chứng: vitest 421 pass, eslint, vue-tsc sạch; chưa chụp ảnh trình duyệt.
