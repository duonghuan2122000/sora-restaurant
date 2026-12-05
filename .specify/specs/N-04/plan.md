# Kế hoạch triển khai: Spike Echo trên Vue nhận sự kiện

**Mã PBI**: N-04
**Liên kết spec**: .specify/specs/N-04/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: TypeScript, Vue 3 (`<script setup>`), Vite. Backend chỉ chạy lại (không sửa) theo N-03 — Rust/laravel-rust 0.1.6.
- Framework / Thư viện chính: `laravel-echo` ^2.6.3 + `pusher-js` ^8.6.0 (đã có trong `app/fe/package.json`), `vue-router`.
- Lưu trữ dữ liệu: không có; chỉ trạng thái cục bộ trong component (`ref`/`reactive`).
- Kiểm thử: kiểm chứng thủ công theo quickstart.md (như N-03), ghi log/ảnh vào `evidence/`; không viết unit test riêng cho logic Echo (trang spike tạm, không phải code nghiệp vụ lâu dài) nhưng vẫn chạy `npm run build`, `npm run test:unit`, `npm run lint` để không phá vỡ test hiện có.
- Nền tảng triển khai: máy phát triển local, không triển khai production.
- Ràng buộc hiệu năng: sự kiện hiển thị trong dưới 2 giây (SC-001), spike hoàn thành trong 2 giờ (SC-004).
- Ràng buộc khác: không sửa backend (ngoài phạm vi N-04); không tạo kênh/sự kiện nghiệp vụ mới; dùng lại `createEcho()` sẵn có, không đổi cấu trúc `echo.ts`.

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md` trong dự án. Đối chiếu với quy ước bắt buộc trong `CLAUDE.md` (gốc), `app/fe/CLAUDE.md`:

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không thanh toán, không multi-tenant | ✅ | Spike không đụng nghiệp vụ, chỉ FE hạ tầng realtime |
| CSS SCSS, nested class, BEM, tiền tố `sora-` | ✅ | View mới dùng class `.sora-echo-spike`, `.sora-echo-spike__...` |
| Gọi WebSocket qua `src/lib/echo.ts` | ✅ | Dùng lại `createEcho()`, không viết lại |
| Mobile-first | ⚠️ | Trang spike tạm, không theo prototype đầy đủ — đã ghi trong spec mục "Ngoài phạm vi"; vẫn đảm bảo đọc được ở màn hình hẹp (layout đơn giản, không cố định bề ngang) |
| Trước khi báo xong: `npm run build`, `npm run test:unit`, `npm run lint` | ✅ | Chạy đủ ba lệnh trước khi hoàn tất |

Không có vi phạm cần ngoại lệ.

## Giai đoạn 0 — Kết quả nghiên cứu

Xem chi tiết tại `research.md`: dùng lại `createEcho()`, dùng lại kênh `spike.reverb` và hai event `BroadcastSpikeQueued`/`BroadcastSpikeImmediate` từ N-03, thêm route `/spike/echo` theo đúng pattern `/spike/auth` đã có, quản lý trạng thái bằng `ref` cục bộ trong view. Không còn điểm `NEEDS CLARIFICATION`.

## Giai đoạn 1 — Thiết kế

- Mô hình dữ liệu: không có (xem spec mục "Thực thể dữ liệu" — không tạo thực thể/migration mới).
- Hợp đồng giao diện: không có hợp đồng mới. Spike chỉ tiêu thụ sự kiện WebSocket đã công bố ở N-03 (kênh public `spike.reverb`, event `BroadcastSpikeQueued` mang `message: string`, `BroadcastSpikeImmediate` mang `message: string`); không có `contracts/` mới vì không thêm API/CLI nào.
- Kịch bản khởi động nhanh: xem `quickstart.md`.

## Cấu trúc dự án dự kiến

```
app/fe/src/views/EchoSpikeView.vue      # Trang spike mới: kết nối Echo, hiển thị trạng thái + danh sách sự kiện
app/fe/src/router/index.ts              # Thêm route /spike/echo (name: echo-spike)
app/fe/src/lib/echo.ts                  # Không sửa logic, chỉ đọc lại để dùng trong view (cập nhật comment nếu cần)
.specify/specs/N-04/evidence/           # Log/ảnh/testcase.md làm bằng chứng kiểm chứng thủ công
docs/yeu-cau-phi-chuc-nang.md           # Mục 7: ghi kết luận spike N-04 (cấu hình client, tên event quan sát được)
```

Không thêm file ở `app/be` (ngoài phạm vi N-04, backend giữ nguyên như N-03).

## Rủi ro & ngoại lệ có lý do

- **Rủi ro**: tên event thực tế qua Pusher-protocol của laravel-rust có thể khác giả định ban đầu (ví dụ có hoặc không có dấu `.` ở đầu khi `listen()`). Giảm rủi ro bằng cách kiểm chứng thủ công trước khi chốt code cuối cùng, ghi lại tên chính xác quan sát được vào `evidence/testcase.md` và `quickstart.md`.
- **Rủi ro**: môi trường Reverb/queue worker không chạy sẵn khi review lại sau này. Giảm rủi ro bằng cách ghi rõ điều kiện tiên quyết trong quickstart.md, dẫn chiếu lại quickstart N-03.
- Không có ngoại lệ vi phạm quy ước dự án cần biện minh.
