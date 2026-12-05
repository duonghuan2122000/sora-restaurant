# Kế hoạch triển khai: Màn thông tin thương hiệu

**Mã PBI**: B-02 · **Spec**: [spec.md](spec.md) · **Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Chỉ FE `app/fe`: Vue 3 + TypeScript, SCSS BEM tiền tố `sora-`, Vitest + @vue/test-utils. Không đổi BE.
- Hợp đồng B-01: `GET /api/brand` (nhóm `api`, công khai) → `{name, logo_url, cover_url, brand_color}` (mọi trường có thể `null`); `PUT /brand` (nhóm `web`, session + CSRF, chỉ Owner) nhận đúng 4 trường, trả bản ghi sau lưu; lỗi 422 theo trường qua `ApiError.errors`.
- Tái dùng: `ImageUploader` (N-23), `useFormErrors` + `FieldError`, `Button`, `AdminLayout`, `adminNav`, store `auth` (`user.role`).
- Không có constitution.md → tuân CLAUDE.md (tiếng Việt, mobile-first, BEM `sora-`).

## Quyết định thiết kế

- Route `/admin/brand` (name `admin-brand`) trong `router/admin.ts`, `meta.ownerOnly`; guard hiện có chuyển người không phải owner về `homeFor(user)` — mở rộng `installAuthGuard` thêm kiểm `meta.ownerOnly` (không phải owner → `/admin`).
- `adminNav` thêm mục `Thương hiệu` (icon `Palette`) và trường tùy chọn `ownerOnly`; `AdminLayout` lọc mục ownerOnly khi `auth.user.role !== 'owner'`.
- Lib `src/lib/brand.ts`: kiểu `Brand`, `fetchBrand()` (`api('/brand')`), `saveBrand(b)` (`web('/brand', PUT)`), `validateBrand(b)` trả lỗi theo trường (tên bắt buộc ≤100; màu rỗng hoặc `/^#[0-9a-fA-F]{6}$/`).
- View `src/views/admin/BrandView.vue`: tải khi mount (trạng thái loading/lỗi + nút Thử lại); form: tên, màu (`<input type=color>` đồng bộ ô nhập mã `#RRGGBB`; ô mã rỗng = không màu), hai `ImageUploader` (`logo`, `cover`); bản xem trước (ảnh bìa nền, logo, tên, thanh màu); nút Lưu khóa khi chưa đổi/đang lưu; thành công → thông báo `role=status` "Đã lưu"; lỗi → `form.setFromError`, giữ nội dung. Ảnh lưu bằng URL do uploader phát (`modelValue`); chuỗi rỗng gửi khi xóa.
- Giao diện sáng/tối dùng token sẵn có; bố cục 1 cột trên điện thoại, 2 cột (form | xem trước) từ 1024px.

## Cấu trúc file

- Mới: `app/fe/src/lib/brand.ts`, `app/fe/src/views/admin/BrandView.vue`, `app/fe/src/__tests__/brand.spec.ts`, `app/fe/src/__tests__/brand-view.spec.ts`.
- Sửa: `router/admin.ts`, `router/guard.ts`, `lib/admin-nav.ts`, `components/admin/AdminLayout.vue`, `app/fe/CLAUDE.md`, `docs/lo-trinh.md`, `docs/nghiep-vu.md` (mục 4.6, ghi màn B-02).

## Kiểm thử

Vitest: `validateBrand` (hợp lệ/tên rỗng/quá dài/màu sai/màu rỗng); `saveBrand`/`fetchBrand` gọi đúng đường dẫn; view (tải và hiện giá trị, trống khi chưa có, sửa+lưu gửi đúng body, lỗi client chặn gửi, lỗi 422 theo trường, lỗi mạng giữ nội dung, nút khóa, màu đồng bộ, xóa ảnh); guard/nav (owner thấy mục, manager không và bị chuyển). Bằng chứng: kết quả Vitest và ảnh chụp render nếu có trình duyệt.

## Rủi ro

- URL ảnh có thể dài gần 500 ký tự: kiểm ở `validateBrand`.
- Phân quyền FE chỉ là tiện lợi; BE (B-01) là chốt chặn thật.
