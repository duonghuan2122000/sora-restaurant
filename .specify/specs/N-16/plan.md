# Kế hoạch triển khai: Layout khách theo prototype

**Mã PBI**: N-16
**Liên kết spec**: .specify/specs/N-16/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: TypeScript, Vue 3, vue-router 4
- Framework / Thư viện chính: Tailwind v4, shadcn-vue, SCSS BEM `sora-` (`<style scoped lang="scss">`), icon lucide
- Lưu trữ dữ liệu: không
- Kiểm thử: Vitest + jsdom (`@vue/test-utils` nếu đã có, nếu không test logic composable + route), chụp ảnh 390/820/1280 px sáng/tối làm bằng chứng
- Ràng buộc khác: không thêm dependency; mobile-first; tham chiếu `.phone`, `.pht`, `.phb`, `.phf` trong `prototype/index.html`

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`. Đối chiếu `app/fe/CLAUDE.md`: SCSS/BEM `sora-`, mobile-first, dùng lại ThemeToggle. Không đụng quyết định nghiệp vụ (chỉ UI).

## Giai đoạn 0 — Kết quả nghiên cứu

Không có NEEDS CLARIFICATION nên không tạo `research.md`. Quyết định:
- Layout là route cha của `/m` (component bọc `<router-view>`), route con giữ nguyên tên `customer-home`.
- Màn hình con đặt dòng phụ đầu trang qua composable `useCustomerShell` (state module-level `subtitle`); nội dung thanh dưới qua component `CustomerFooter` dùng `Teleport` vào vùng thanh dưới; một bộ đếm cho biết có footer để ẩn/hiện thanh dưới.
- ThemeToggle hiện tại là 3 nút chữ; đầu trang dùng biến thể gọn (nút icon tuần hoàn sáng/tối/hệ thống) thêm vào ThemeToggle qua prop `compact`, không đổi hành vi mặc định.
- Màu dùng biến Tailwind/shadcn sẵn có (bg-background, border, muted-foreground) cho khớp prototype.

## Giai đoạn 1 — Thiết kế

Không có mô hình dữ liệu hay hợp đồng API.

## Cấu trúc dự án dự kiến

- `app/fe/src/layouts/CustomerLayout.vue`: khung đầu trang (logo, tên thương hiệu, subtitle, ThemeToggle compact), vùng nội dung cuộn, thanh dưới; khung tối đa ~420 px căn giữa, bo góc/viền ở ≥768 px; đệm `env(safe-area-inset-bottom)`.
- `app/fe/src/layouts/useCustomerShell.ts`: state `subtitle`, bộ đếm footer, hàm `setSubtitle`.
- `app/fe/src/components/customer/CustomerFooter.vue`: Teleport nội dung vào thanh dưới.
- `app/fe/src/components/ThemeToggle.vue`: thêm prop `compact`.
- `app/fe/src/router/customer.ts`: route cha `/m` + children.
- `app/fe/src/views/placeholder/CustomerHomeView.vue`: dùng khung, nội dung dài mẫu + footer mẫu.
- `app/fe/src/__tests__/customerLayout.spec.ts`, cập nhật `router.spec.ts` nếu cần.
- Cập nhật `app/fe/CLAUDE.md` (mục layout khách), `docs/lo-trinh.md`, wiki.

## Rủi ro & ngoại lệ có lý do

- Teleport cần vùng đích đã mount: layout luôn render vùng thanh dưới (ẩn bằng CSS khi bộ đếm = 0) nên an toàn.
- Dữ liệu chi nhánh/bàn thật chưa có (F-03): dùng giá trị mẫu ở trang tạm.
