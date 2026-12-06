# Kế hoạch triển khai: RT-01 — Ủy quyền kênh realtime theo chi nhánh

**Mã PBI**: RT-01 · Chế độ gọn (Giờ ≤ 2, spec không còn [CẦN LÀM RÕ])

## File sẽ thêm/sửa

- `app/be/src/routes/channels.rs`: thêm hàm `branch_service` (kênh `branch.{id}.service`) và `branch_kitchen` (kênh `branch.{id}.kitchen`); đăng ký `channel.private("branch.{id}.service", branch_service)` và tương tự cho kitchen. **Giữ nguyên** `spike.private`/`spike.denied` — `app/be/tests/broadcast_auth.rs` của N-05 còn tham chiếu, gỡ không thuộc phạm vi RT-01 (điều chỉnh so với Giả định ban đầu trong spec, ưu tiên không phá vỡ test đã có; ghi lại ở wiki-note).
- `app/be/src/http/middleware/branches.rs`: không sửa logic, chỉ tái dùng `branch_access(&user, branch_id)` — đã trả 403 khi không được giao, 404 khi Owner mà chi nhánh không tồn tại; với kênh, map cả hai lỗi về từ chối (false), không map thành abort.
- `app/be/tests/channels_realtime.rs` (mới): test ủy quyền cho 2 kênh theo 9 kịch bản trong spec.
- `.specify/specs/RT-01/evidence/`: log `cargo test` (hoặc trích đoạn) làm bằng chứng.
- `.specify/specs/RT-01/wiki-note.md`: ghi chú theo chế độ `--batch`.

## Quyết định kỹ thuật chính

- Dùng `laravel::auth::Auth<User>` lấy user hiện tại trong handler kênh (như `spike_private` ở N-05), parse `{id}` từ tên kênh qua tham số động của `Channels` (framework tự bind theo path kênh, xem cách N-05 dùng `Authenticated<User>` — kiểm tài liệu `auth-and-authorization` nếu cú pháp tham số kênh khác).
- Vai trò: dùng lại `SERVICE` (Owner/Manager/Staff) cho `branch.{id}.service`, `KITCHEN` (Owner/Manager/Kitchen) cho `branch.{id}.kitchen` từ `http::middleware::roles` — khớp đúng FR-001/FR-002, không định nghĩa nhóm vai trò mới.
- Chi nhánh được giao: gọi `branches::branch_access(&user, branch_id)` của A-05; handler kênh trả `bool` nên map `Ok(())` → `true`, `Err(_)` → `false` (bất kể lỗi là 403 hay 404) — giữ đúng Giả định "không lộ 404 vs 403" ở tầng ủy quyền kênh.
- Chưa đăng nhập: `auth.user().await?` trả `None` → trả `false` ngay, không gọi `branch_access`.
- Không gỡ `spike.private`/`spike.denied` trong PR này để tránh phá vỡ `broadcast_auth.rs` (test N-05 đã `✅`); việc dọn kênh thử để task khác/khi RT-04, RT-05 thay hẳn bằng sự kiện thật.

## Điểm rủi ro / BR liên quan

- BR vai trò & phân quyền (docs/nghiep-vu.md mục 2): phải đúng Owner luôn qua mọi chi nhánh còn tồn tại, Manager/Staff/Kitchen chỉ qua chi nhánh được giao.
- Rủi ro cú pháp tham số động trong khai báo kênh (`branch.{id}.service`) của Laravel for Rust 0.1.6 — đọc `auth-and-authorization` skill/docs crate trước khi viết, vì N-05 chỉ dùng kênh tĩnh không có tham số.
- Nếu xoá kênh thử N-05 làm vỡ test cũ của N-05 → sửa cùng PR này (phạm vi dọn dẹp trực tiếp liên quan, không tính là lan phạm vi).
