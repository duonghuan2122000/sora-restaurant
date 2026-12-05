# Sora Restaurant

App web thực đơn QR cho **chuỗi quán của chính chủ dự án** (không phải SaaS): khách quét QR tại bàn để xem menu và gọi món; nhân viên xác nhận, bếp làm món; chủ chuỗi quản lý menu, giá, chi nhánh và xem doanh thu.

Trả lời và viết tài liệu, comment, commit message bằng **tiếng Việt**.

## Tài liệu — đọc trước khi làm

| File | Nội dung |
| --- | --- |
| `docs/nghiep-vu.md` | Nghiệp vụ đầy đủ: vai trò, luồng khách, menu, đa chi nhánh, xử lý đơn, quy tắc BR-01…BR-17, **mô hình dữ liệu (mục 8)**, báo cáo, lộ trình |
| `docs/lo-trinh.md` | Lộ trình chia hạng mục dưới 4 giờ theo đợt/làn, phụ thuộc, tiêu chí xong — chọn việc từ đây |
| `docs/yeu-cau-phi-chuc-nang.md` | Công nghệ, kiến trúc, S3/Garage, broadcasting/Reverb, bảo mật, điểm cần chốt |
| `prototype/index.html` | Bản chạy thử giao diện (HTML tĩnh) — tham khảo UX/UI cho frontend thật |

Khi thay đổi nghiệp vụ hoặc công nghệ, cập nhật các file trong `docs/` cho khớp.

**Trước khi bắt đầu một task cần hiểu sâu nghiệp vụ, kiến trúc hoặc lộ trình** (không chỉ sửa 1 dòng nhỏ): đọc `wiki/index.md` trước để biết page nào liên quan, rồi đọc page đó trong `wiki/` (tổ chức theo thư mục `nghiep-vu/`, `cong-nghe/`, `lo-trinh/`, `prototype/`). Wiki là tri thức đã biên soạn từ `docs/`, `prototype/` và trạng thái code thật — đọc nhanh hơn và có cross-reference, nhưng `docs/*.md` vẫn là nguồn thẩm quyền cao nhất khi có mâu thuẫn. Dùng skill `sora-wiki` để ingest nguồn mới hoặc cập nhật wiki sau khi code có tiến triển.

## Quyết định đã chốt (không tự ý đổi)

- **Không có thanh toán**: không thu tiền, không QR chuyển khoản, không phí phục vụ/VAT, không hóa đơn điện tử. Phiên bàn chỉ có `open → closed` (nhân viên đóng bàn khi khách về).
- **Đa chi nhánh, một thương hiệu**: menu chung do Owner quản lý; mỗi chi nhánh ghi đè giá, trạng thái, bật/tắt bán, khung giờ. Giá hiệu lực = giá chi nhánh nếu có, không thì giá chung.
- **Không multi-tenant**: không cột tenant; thông tin thương hiệu là 1 bản ghi (`brand_settings`). Dữ liệu vận hành gắn `branch_id`.
- **Món riêng chi nhánh**: Manager đề xuất, **Owner duyệt** mới lên menu (draft → pending → approved / rejected kèm lý do). Sửa tên/giá/ảnh/mô tả món đã duyệt cũng phải duyệt lại.
- **Mặc định nhân viên xác nhận đơn** trước khi xuống bếp (`branches.auto_confirm = false`).
- Vai trò: `owner`, `manager` (1 hoặc nhiều chi nhánh), `staff`, `kitchen`; khách không đăng nhập.
- Giá luôn tính lại ở server khi gửi đơn; đơn lưu snapshot tên/giá. Tiền là **số nguyên VNĐ**.
- "Doanh thu" = giá trị món đã phục vụ của các bàn đã đóng.

## Cấu trúc repo

```
docs/         Nghiệp vụ và yêu cầu phi chức năng
prototype/    Prototype HTML
app/be/       Backend API — Laravel for Rust 0.1.6
app/fe/       Frontend — Vue 3 (create-vue) + shadcn-vue
```

## Backend — `app/be`

- **Laravel for Rust `=0.1.6`** (beta, ghim cứng trong `Cargo.toml`), features `database-mysql`, `s3`, `reverb`. Rust 1.99 (`rust-toolchain.toml`).
- **Chỉ là API JSON**, không dùng Inertia/React. Route trong `src/routes/api.rs` (tự có tiền tố `/api`); kênh broadcasting trong `src/routes/channels.rs` (`POST /broadcasting/auth`).
- **Framework còn mới, kiến thức có sẵn về nó có thể sai.** Tài liệu đúng phiên bản nằm trong crate — đọc ở đó trước khi viết code:
  `~/.cargo/registry/src/*/laravel-rust-0.1.6/docs/` (chạy `cargo fetch` nếu chưa có). Trang web: https://laravel.com/rust/docs
- Lệnh (không có Laravel CLI thì dùng `cargo run -- <lệnh>`):

```sh
cd app/be
cp .env.example .env && cargo run -- key:generate
cargo run                 # server http://127.0.0.1:8000
cargo run -- migrate
cargo run -- route:list
cargo test
cargo fmt --check && cargo clippy --all-targets
```

- Migration đặt thẳng trong `database/migrations/` (không thư mục con); `build.rs` theo dõi thư mục này.
- `REVERB_APP_SECRET` phải có giá trị, nếu trống thì app không khởi động (kể cả `key:generate`).
- Khi có migration đầu tiên: bật `.refresh_database()` trong `src/testing.rs` và cấu hình MySQL cho test.
- Lưu file: Garage qua disk `s3` (`AWS_ENDPOINT`, `AWS_USE_PATH_STYLE_ENDPOINT=true`, `AWS_DEFAULT_REGION=garage`).

## Frontend — `app/fe`

- Vue 3 + TypeScript + vue-router + Pinia + Vitest; Tailwind CSS v4; **shadcn-vue** (`components.json`: style new-york, màu neutral, icon lucide). Component UI ở `src/components/ui/`.
- Gọi backend qua `src/lib/api.ts` (`VITE_API_URL`); WebSocket qua `src/lib/echo.ts` (Laravel Echo + pusher-js, broadcaster `reverb`).
- Giao diện **mobile-first**, phải dùng tốt ở ~390px (điện thoại), ~820px (iPad), ≥1280px (laptop). Tham khảo `prototype/index.html`.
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

## Trước khi báo xong

- Backend: `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` đều qua.
- Frontend: `npm run build`, `npm run test:unit`, `npm run lint` đều qua.
- Thay đổi nghiệp vụ/công nghệ đã phản ánh vào `docs/`.
