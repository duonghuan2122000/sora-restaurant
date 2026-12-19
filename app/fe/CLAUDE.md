# Frontend — `app/fe`

Xem `CLAUDE.md` ở gốc repo cho tổng quan dự án, nghiệp vụ và quyết định đã chốt; `wiki/index.md` cho tri thức sâu hơn.

- Vue 3 + TypeScript + vue-router + Pinia + Vitest; Tailwind CSS v4; **shadcn-vue** (`components.json`: style new-york, màu neutral, icon lucide). Component UI ở `src/components/ui/`.
- CSS viết bằng **SCSS**, dùng **nested class**, đặt tên theo chuẩn **BEM** và **bắt đầu bằng `sora-`** (ví dụ: `.sora-menu-card`, `.sora-menu-card__title`, `.sora-menu-card--active`).
- Gọi backend qua `src/lib/api.ts` (`VITE_API_URL`); WebSocket qua `src/lib/echo.ts` (Laravel Echo + pusher-js, broadcaster `reverb`).
- Giao diện **mobile-first**, phải dùng tốt ở ~390px (điện thoại), ~820px (iPad), ≥1280px (laptop). Tham khảo `prototype/index.html` (gốc repo).
- Lệnh:

```sh
cd app/fe
cp .env.example .env
npm install
npm run dev
npm run build        # gồm type-check
npm run test:unit
npm run lint
npm run format
```

- Thêm component: `npx shadcn-vue@latest add <tên>`.
- Nếu `npm install` (npm 10) lỗi `Cannot read properties of null (reading 'edgesOut')`, dùng `npx npm@11 install`.

CI: `.github/workflows/fe.yml` chạy oxlint, eslint (không `--fix`), `npm run build`, `npx vitest run` trên mỗi PR đụng `app/fe/**`.

## Trước khi báo xong

- `npm run build`, `npm run test:unit`, `npm run lint` đều qua.
- Thay đổi nghiệp vụ/công nghệ đã phản ánh vào `docs/` (gốc repo).

## Router và giao diện sáng/tối

- Route tách theo bề mặt: `src/router/customer.ts` (`/m`), `admin.ts` (`/admin`), `kds.ts` (`/kds`); `index.ts` chỉ ghép. Thêm route chỉ sửa file của bề mặt đó.
- Layout khách: `src/layouts/CustomerLayout.vue` là route cha của `/m` (đầu trang cố định, vùng nội dung cuộn, thanh dưới cố định, khung ≤420 px căn giữa ở ≥768 px). Màn hình con đặt dòng phụ bằng `useCustomerSubtitle()` và đặt nút thanh dưới bằng `<CustomerFooter>` (Teleport `defer`; thanh dưới tự ẩn khi không có footer). Route khách mới thêm vào `children` trong `router/customer.ts`.
- Layout quản trị: `components/admin/AdminLayout.vue` (thanh bên cố định từ 768px, dưới đó là drawer mở bằng nút menu) bọc mọi route con của `/admin` trong `router/admin.ts`; thêm màn hình = thêm route con + (nếu cần) mục trong `lib/admin-nav.ts` (mục chưa có route tự hiển thị mờ).
- Chế độ sáng/tối: `src/lib/theme.ts` (`useTheme`, `initTheme`), điều khiển `components/ThemeToggle.vue`; lưu `localStorage` khóa `sora-theme`, mặc định theo hệ thống.
- Layout KDS: `src/layouts/KdsLayout.vue` (toàn màn hình, nền tối ép bằng class `dark` ở gốc, chữ lớn, slot `actions` ở đầu trang); mọi route `/kds` là con của layout này trong `router/kds.ts`.

## Tải ảnh (N-23)

- `src/components/ImageUploader.vue`: `<ImageUploader purpose="logo|cover|item" v-model="url" :disabled />`; phát thêm `uploaded` (`UploadedImage` có `path` để lưu, `url` để hiển thị). Chọn/kéo thả, xem trước, tiến độ, lỗi, thử lại, xóa.
- Logic ở `src/lib/imageUpload.ts`: `validateImage` (JPG/PNG/WebP, ≤ 5 MB) và `uploadImage` (presign → PUT bằng XHR → confirm của N-21, hủy bằng `AbortSignal`).

## Màn thương hiệu (B-02)

- Route `/admin/brand` (`views/admin/BrandView.vue`, `meta.ownerOnly`): guard chuyển người không phải owner về `/admin`; `adminNav` có cờ `ownerOnly` và `AdminLayout` ẩn mục đó với vai trò khác.
- Logic ở `src/lib/brand.ts`: `fetchBrand` (`GET /api/brand`), `saveBrand` (`PUT /brand`, thay cả 4 trường), `validateBrand` (tên ≤100, màu `#RRGGBB`, ảnh ≤500). Ảnh lưu bằng URL do `ImageUploader` phát.

## Xử lý lỗi API

- `api()`/`web()` ném `ApiError` theo quy ước N-12: `status`, `code`, `message` (tiếng Việt), `errors` (tên trường → mảng thông báo). Phản hồi sai quy ước → thông báo chung tiếng Việt, mã `unknown_error`; mất mạng → status 0, mã `network_error`.
- Form dùng `useFormErrors()` (`src/lib/formErrors.ts`): `setFromError(e)` trong `catch`, `clearField(name)` khi sửa ô, `clear()` trước khi gửi; hiện lỗi dưới ô bằng `<FieldError :errors="form.all('tên')" />`. Lỗi của trường không có ô: `orphans(form.errors, [...các trường])`.

## Đăng nhập và chặn route (A-03)

- Store `src/stores/auth.ts`: `user` (`AuthUser`: name, email, phone, role, branches), `init()` (khôi phục phiên một lần bằng `/auth/me`), `login(login, password)` (số điện thoại hoặc email), `logout()` và `clear()` luôn xóa store. Phiên nằm ở cookie của máy chủ, không lưu token ở `localStorage`.
- Route `/login` ở `src/router/auth.ts` (`meta.guestOnly`); `/admin`, `/kds` có `meta.requiresAuth`. Guard ở `src/router/guard.ts` (`installAuthGuard`): chưa đăng nhập → `/login?redirect=…`; đã đăng nhập mở `/login` → trang `redirect` (chỉ đường dẫn nội bộ, `safeRedirect`) hoặc `homeFor(user)` (bếp → `/kds`, còn lại → `/admin`). Route mới cần đăng nhập chỉ cần nằm dưới cha có `requiresAuth`.
- `lib/api.ts` có `setUnauthorizedHandler`: 401 ở yêu cầu thường (trừ `/auth/*`) → `main.ts` xóa store và đưa về `/login`.
- Nút đăng xuất: `components/LogoutButton.vue` (thanh trên `AdminLayout`, trang KDS). Chưa phân quyền theo vai trò ở FE.

## Chọn chi nhánh làm việc (A-06)

- Store `auth`: `branchId` (lưu `sessionStorage` khóa `sora-work-branch`, xóa khi `clear()`/đăng nhập mới), `currentBranch` (chi nhánh duy nhất, hoặc đã chọn và còn được giao), `needsBranch` (không phải owner và chưa có `currentBranch`), `selectBranch(id)` (bỏ qua id không được giao).
- Route `/chon-chi-nhanh` (`router/branch.ts`, `meta.branchOptional`): guard chuyển mọi route `requiresAuth` sang đây kèm `redirect` khi `needsBranch`; không có chi nhánh nào thì màn này báo "chưa được giao chi nhánh" kèm đăng xuất. Chủ chuỗi không bị bắt buộc chọn.
- `components/BranchSwitcher.vue` trên thanh trên `AdminLayout` và `KdsLayout`: một chi nhánh chỉ hiện tên, nhiều chi nhánh là `<select>` đổi ngay. Màn vận hành lấy chi nhánh từ `auth.currentBranch`.

## Màn danh sách nhân viên (A-10)

- Route `/admin/staff` (`views/admin/StaffListView.vue`, `meta.managementOnly`): guard chuyển vai trò không phải owner/manager về `/admin`; `adminNav` có cờ `managementOnly`, `AdminLayout` ẩn mục với staff/kitchen.
- Logic `src/lib/staff.ts`: `fetchStaff` (`GET /users` bằng `web()`), `fetchBranches` (`GET /branches` cho ô lọc), `buildStaffQuery`, `ROLE_LABELS`. Lọc vai trò/chi nhánh/trạng thái/từ khóa (debounce 300 ms), phân trang; thêm/sửa/khóa ở A-11.

## Form nhân viên, khóa, đặt lại mật khẩu (A-11)

- Hộp thoại ngay trên `StaffListView` (không có route riêng): `components/admin/StaffFormDialog.vue` (tạo/sửa), `StaffConfirmDialog.vue` (xác nhận khóa/mở khóa), `StaffPasswordDialog.vue` (đặt lại mật khẩu, nhập 2 lần).
- Logic `lib/staff.ts`: `createStaff` (`POST /users`), `updateStaff` (`PATCH /users/{id}`), `setStaffActive` (`/deactivate`, `/activate`), `resetStaffPassword` (`/password`), `validateStaff`, `buildStaffPayload` (chỉ gửi `stations` khi là bếp), `canManage` (ẩn thao tác cho Owner, chính mình, và Manager đụng Manager; máy chủ vẫn là chốt chặn).
- Manager chỉ thấy vai trò Phục vụ/Bếp và không đổi được vai trò khi sửa; bếp chỉ một chi nhánh + trạm bắt buộc. Lỗi 422 hiện dưới đúng ô bằng `useFormErrors`.

## Màn chi nhánh (B-04)

- Route `/admin/branches` (`views/admin/BranchListView.vue`, `meta.managementOnly`); mục "Chi nhánh" trong `adminNav` có cờ `managementOnly`. Chỉ owner thấy nút Thêm/Sửa; manager chỉ xem.
- Hộp thoại `components/admin/BranchFormDialog.vue` (mã, tên, địa chỉ, SĐT; không route riêng). Logic `lib/branches.ts`: `fetchBranchList`, `createBranch` (`POST /branches`), `updateBranch` (`PUT /branches/{id}`), `validateBranch`, `buildBranchPayload` (ô trống → `null`).

## Màn danh mục (C-02)

- Route `/admin/menu/categories` (`views/admin/CategoryListView.vue`, `meta.ownerOnly`); mục "Danh mục" trong `adminNav` (`ownerOnly`). API C-01 chỉ cho Owner.
- Hộp thoại `components/admin/CategoryFormDialog.vue` (tên ≤60, khung giờ từ/đến tùy chọn đủ cặp, hiển thị); ẩn/hiện nhanh và xóa có xác nhận ngay trên danh sách (409 `category_not_empty` → thông báo riêng). Kéo thả sắp thứ tự là C-14.
- Logic `lib/categories.ts`: `fetchCategories`, `createCategory`, `updateCategory`, `setCategoryVisible`, `deleteCategory`, `validateCategory`, `buildCategoryPayload` (giờ trống → `null`), `formatTimeRange`.

## Màn khu vực (D-02)

- Route `/admin/areas` (`views/admin/AreaListView.vue`, `meta.managementOnly`); mục "Khu vực" trong `adminNav` (`managementOnly`). Lấy chi nhánh từ `auth.currentBranch` (A-06); chưa chọn (owner nhiều chi nhánh) → báo chọn ở `BranchSwitcher`, không gọi API.
- Hộp thoại `components/admin/AreaFormDialog.vue` (chỉ tên ≤60); sắp thứ tự bằng nút lên/xuống gọi ngay API `reorder` (D-01), lỗi thì khôi phục thứ tự cũ; xóa có xác nhận (409 `area_not_empty` → thông báo riêng).
- Logic `lib/areas.ts`: `fetchAreas`, `createArea`, `updateArea`, `reorderAreas`, `deleteArea`, `validateArea`, `buildAreaPayload`.

## Màn nhóm tùy chọn (C-10)

- Route `/admin/menu/option-groups` (`views/admin/OptionGroupListView.vue`, `meta.ownerOnly`); mục "Tùy chọn" trong `adminNav`. Hộp thoại `components/admin/OptionFormDialog.vue` dùng chung cho nhóm (`mode="group"`) và lựa chọn (`mode="option"`).
- Hết hàng/còn hàng nhanh, xóa có xác nhận, đổi thứ tự bằng nút lên/xuống gọi `reorder` (C-09); mỗi thao tác ghi xong tải lại danh sách.
- Logic `lib/optionGroups.ts`: `fetchOptionGroups`, `create/update/deleteGroup`, `create/update/deleteOption`, `setOptionSoldOut`, `reorderOptions`, `validateGroup`, `validateOption`, `describeSelect`.

## Màn KDS (K-02)

- `/kds` = `views/kds/KdsBoardView.vue`; logic ở `lib/kdsCards.ts` (`fetchKitchenItems` theo hợp đồng K-01, `groupByBatch` gom thẻ theo `batch_id`, `waitMinutes`). Bếp không gửi `?station`; owner/manager chọn trạm. Thăm dò 30 giây (realtime ở RT-05).
- Thẻ quá ngưỡng đổi màu (K-05): `fetchKitchenAlertMinutes` đọc `GET /branches/{id}/kitchen/settings` (`kitchen_alert_minutes`, vai trò Bếp/Quản lý/Chủ); `isOverdue` = `waitMinutes >= ngưỡng` (mặc định `KITCHEN_ALERT_DEFAULT = 15` khi lỗi); thẻ quá giờ gắn class `sora-kds-card--alert`. Chỉ áp dụng lưới thẻ, không áp dụng chế độ gộp món.
- Chuyển trạng thái + Hoàn tác 10 giây (K-04): nút "Sẵn sàng" từng món, "Sẵn sàng cả thẻ"; logic `lib/kdsCards.ts` gọi K-03 (`markItemReady`, `markBatchReady`, `undoReady`, gửi `?station=` khi không phải bếp). Một cửa sổ Hoàn tác cho thao tác gần nhất, đếm ngược 10 giây; 409/404 hiện lỗi, đóng Hoàn tác và tải lại bảng; chế độ Gộp món không có nút chuyển trạng thái.
