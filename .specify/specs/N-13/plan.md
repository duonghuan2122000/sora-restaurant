# Kế hoạch triển khai: Đọc lỗi API và hiện lỗi theo trường

**Mã PBI**: N-13
**Liên kết spec**: .specify/specs/N-13/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: TypeScript, Vue 3 (script setup), Vite.
- Thư viện: không thêm mới. Dùng `fetch`, Vue `ref`/`reactive`; CSS SCSS, nested, BEM tiền tố `sora-`.
- Lưu trữ dữ liệu: không.
- Kiểm thử: Vitest (+ `@vue/test-utils` nếu đã có; nếu không, chỉ test logic thuần và composable).
- Hợp đồng nguồn: `.specify/specs/N-12/contracts/error-response.md` (`code`, `message`, `errors{field: string[]}`).
- Ràng buộc: giữ nguyên `ApiError.status` và `instanceof ApiError` (auth store dùng); `readXsrfToken`, `api`, `web` không đổi chữ ký.

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; đối chiếu `CLAUDE.md` / `app/fe/CLAUDE.md`.

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Tiếng Việt cho tài liệu, comment | ✅ | |
| SCSS nested + BEM `sora-` | ✅ | Component lỗi trường dùng `sora-field-error` |
| Gọi API qua `src/lib/api.ts` | ✅ | Mở rộng đúng file này |
| build/test/lint qua | ✅ | Kiểm tra ở bước implement |

## Giai đoạn 0 — Kết quả nghiên cứu

Xem `research.md`.

## Giai đoạn 1 — Thiết kế

- Hợp đồng: dùng lại hợp đồng N-12, không tạo hợp đồng mới.
- Kịch bản khởi động nhanh: xem `quickstart.md`.

### Thiết kế

1. `ApiError` (trong `src/lib/api.ts`): giữ `status`, `message`; thêm `code: string` (mặc định `unknown_error`) và `errors: Record<string, string[]>` (mặc định `{}`). Hàm `firstError(field)` không cần: để composable lo.
2. `parseApiError(response)`: đọc JSON an toàn; nếu có `code`/`message` chuỗi thì dùng, `errors` chỉ nhận object có giá trị mảng chuỗi; ngược lại dùng thông báo chung tiếng Việt theo trạng thái (không dùng `statusText` tiếng Anh). Mất kết nối (fetch ném lỗi) → `ApiError(0, 'network_error', ...)`.
3. `src/lib/formErrors.ts`: composable `useFormErrors()` trả `errors` (reactive), `message` (thông báo chung), `setFromError(e)`, `clear()`, `clearField(name)`, `first(name)`, `all(name)`. Lỗi theo trường không có ô trên form: component/form tự gọi `orphans(fields)` để gom vào thông báo chung (hàm tiện ích thuần).
4. `src/components/FieldError.vue`: nhận `errors?: string[]`, hiện từng thông báo dưới ô, `role="alert"`, class `sora-field-error`.

## Cấu trúc dự án dự kiến

- sửa `app/fe/src/lib/api.ts`
- thêm `app/fe/src/lib/formErrors.ts`
- thêm `app/fe/src/components/FieldError.vue`
- thêm `app/fe/src/__tests__/api-error.spec.ts`, `form-errors.spec.ts`
- cập nhật `app/fe/CLAUDE.md` (mục ngắn về xử lý lỗi), docs nếu cần

## Rủi ro & ngoại lệ có lý do

- Test auth hiện có mock `Response('{}', {status: 401})` — phải vẫn qua (JSON không đúng quy ước → lỗi chung, status giữ nguyên).
- Phản hồi 204/body rỗng khi lỗi: bắt lỗi parse JSON.
