# Kế hoạch triển khai: Chọn chi nhánh làm việc

**Mã PBI**: A-06
**Hạng mục lộ trình**: A-06
**Liên kết spec**: .specify/specs/A-06/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

| Hạng mục | Giá trị |
|---|---|
| Ngôn ngữ / Runtime | TypeScript, Vue 3 `<script setup>` |
| Thư viện chính | Pinia, vue-router, shadcn-vue `Button`, lucide, SCSS BEM `sora-` |
| Lưu trữ | `sessionStorage` khóa `sora-work-branch` (id chi nhánh); danh sách chi nhánh lấy từ `auth.user.branches` (A-03) |
| Kiểm thử | Vitest + @vue/test-utils + jsdom |
| Phạm vi | Chỉ FE, không thêm API |

Không còn `NEEDS CLARIFICATION`.

## Kiểm tra theo hiến pháp dự án (`app/fe/CLAUDE.md`)

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| SCSS lồng, BEM tiền tố `sora-` | ✅ | `.sora-branch-picker`, `.sora-branch-select` |
| Route tách theo bề mặt, `index.ts` chỉ ghép | ✅ | Thêm `router/branch.ts` cho `/chon-chi-nhanh` |
| Không đổi quyết định đã chốt | ✅ | Owner có quyền mọi chi nhánh, không bắt buộc chọn |

## Giai đoạn 0 — Quyết định

- **Nơi lưu**: store `auth` giữ `branchId`, đọc/ghi `sessionStorage` (mất khi đóng tab và khi đăng xuất/clear). Phương án `localStorage` bị loại vì nghiệp vụ yêu cầu chọn mỗi lần đăng nhập.
- **Chi nhánh hiệu lực** (`currentBranch`): chi nhánh có id = `branchId` nếu còn trong `user.branches`; nếu chỉ có 1 chi nhánh thì chính nó; ngược lại `null` (FR-002, FR-009).
- **Cần chọn** (`needsBranch`): có `user`, vai trò khác `owner`, chưa có `currentBranch`. Owner (không có bản ghi `user_branches`, toàn quyền mọi chi nhánh) không bị bắt buộc; nếu owner có ≥2 chi nhánh được giao thì vẫn dùng bộ chọn nhưng không chặn.
- **Không có chi nhánh** (non-owner, `branches` rỗng): màn `/chon-chi-nhanh` hiện thông báo + nút đăng xuất (FR-010).
- **Guard**: sau kiểm đăng nhập, route `requiresAuth` (không phải `meta.branchOptional`) mà `needsBranch` → chuyển `/chon-chi-nhanh?redirect=…`. Route chọn có `meta.requiresAuth` + `meta.branchOptional`; nếu đã có chi nhánh hoặc không cần chọn thì chuyển về `redirect` hoặc `homeFor`.
- **Sau đăng nhập**: `guestOnly` chuyển về redirect/home → guard lần sau chặn tiếp và đưa sang màn chọn; giữ được redirect.
- **Thanh trên**: component `BranchSwitcher.vue` dùng chung cho `AdminLayout` và `KdsLayout`: một chi nhánh → nhãn tên; nhiều → `<select>` gốc (dễ dùng cảm ứng), chọn là đổi ngay.

## Giai đoạn 1 — Thiết kế

Store `auth` bổ sung: `branchId`, `branches` (computed), `currentBranch`, `needsBranch`, `selectBranch(id)` (bỏ qua id không thuộc danh sách), `clear()` xóa `branchId` và `sessionStorage`.

## Cấu trúc dự án dự kiến

```text
app/fe/src/
  stores/auth.ts                 + branchId, currentBranch, needsBranch, selectBranch
  router/guard.ts                + chặn khi needsBranch, meta.branchOptional
  router/branch.ts               route /chon-chi-nhanh
  router/index.ts                ghép branchRoutes
  views/BranchSelectView.vue     màn chọn chi nhánh
  components/BranchSwitcher.vue  bộ chọn trên thanh trên
  components/admin/AdminLayout.vue, layouts/KdsLayout.vue   gắn BranchSwitcher
  __tests__/branch.spec.ts       store + guard + switcher + view
```

## Rủi ro

- Thanh trên hẹp ở 390 px: bộ chọn co `max-width` + ellipsis.
- Test cũ dùng user có `branches: []` với vai trò owner: owner không bị chặn nên không vỡ.
