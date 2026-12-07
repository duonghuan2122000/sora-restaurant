---
description: Thi công toàn bộ task trong tasks.md của một PBI, tương đương /speckit.implement
argument-hint: <mã-hạng-mục>
allowed-tools: Read, Write, Edit, Glob, Grep, Bash
model: claude-haiku-5-5
effort: low
---

## Đầu vào

```text
$ARGUMENTS
```

Tham số đầu tiên (`$1`) là **Mã PBI** (bắt buộc) — mã hạng mục trong `docs/lo-trinh.md` (dạng `N-01`, `A-05`, `RT-03`...) hoặc mã tự chọn cùng dạng cho tính năng ngoài lộ trình.

## Kiểm tra đầu vào

1. Nếu `$1` rỗng hoặc không khớp dạng mã (`<1-2 chữ viết hoa>-<2-3 số>`, ví dụ `N-01`) → dừng, báo lỗi cách dùng: `/sora-implement <mã-hạng-mục>`.
2. Kiểm tra `.specify/specs/$1/tasks.md` tồn tại:
   - Nếu **không** → dừng lại, báo: "Chưa có tasks.md cho PBI $1. Hãy chạy `/sora-task $1` trước." Không tự bịa task để thi công.

## Quy trình thực hiện

1. **Kiểm tra checklist (nếu có)**: nếu tồn tại `.specify/specs/$1/checklists/`, quét toàn bộ file trong đó, đếm số dòng `- [ ]` (chưa xong) và `- [x]`/`- [X]` (đã xong) cho từng checklist. Hiển thị bảng trạng thái:

   ```text
   | Checklist       | Tổng | Đã xong | Chưa xong | Trạng thái |
   |-----------------|------|---------|-----------|------------|
   | requirements.md | 12   | 12      | 0         | ✓ ĐẠT      |
   ```

   - Nếu còn checklist chưa hoàn tất: dừng lại và hỏi người dùng "Một số checklist chưa hoàn tất. Bạn có muốn tiếp tục thi công không? (có/không)". Chỉ tiếp tục khi người dùng xác nhận "có".
   - Nếu tất cả đã đạt: tự động tiếp tục sang bước 2.

2. **Nạp toàn bộ ngữ cảnh** từ `.specify/specs/$1/`:
   - **Bắt buộc**: `tasks.md`, `plan.md`
   - **Nếu có**: `data-model.md`, `contracts/`, `research.md`, `quickstart.md`, `.specify/memory/constitution.md`

3. **Kiểm tra thiết lập dự án**: xác định loại dự án (Node.js, Python, .NET, Go...) dựa trên plan.md và các file cấu hình có sẵn (package.json, requirements.txt, *.csproj, go.mod...). Đảm bảo các file ignore cần thiết (.gitignore, .dockerignore...) tồn tại và có pattern phù hợp với công nghệ đang dùng; nếu thiếu thì tạo, nếu đã có thì chỉ bổ sung pattern còn thiếu chứ không ghi đè toàn bộ.

4. **Phân tích tasks.md**: đọc từng pha (Setup, Foundational, User Story..., Polish), xác định:
   - Task nào tuần tự, task nào có thể chạy song song (`[P]`)
   - Task nào đã đánh dấu `[x]`/`[X]` (bỏ qua, không làm lại)

5. **Thi công theo từng pha, đúng thứ tự**:
   - Nếu có plugin/skill `ponytail` trong danh sách skill khả dụng: gọi `Skill ponytail:ponytail` **một lần** trước khi viết code của pha đầu tiên (không cần gọi lại mỗi task) — áp dụng nguyên tắc "đã có helper/service nào trong `app/be/src/services/`, `app/fe/src/lib/` chưa, dùng lại trước khi viết mới" cho toàn bộ hạng mục. Nếu không có skill này (môi trường chưa cài), bỏ qua, không báo lỗi.
   - Hoàn thành trọn vẹn một pha trước khi sang pha kế tiếp.
   - Tôn trọng phụ thuộc: task tuần tự làm theo đúng thứ tự; các task `[P]` có thể xử lý cùng lúc nếu không đụng chung file.
   - Nếu tasks.md có task kiểm thử, viết và chạy test trước khi cài đặt phần tương ứng (TDD).
   - Task cùng đụng vào một file phải làm tuần tự, không song song.
   - Sau mỗi task hoàn thành, **đánh dấu `[X]`** ngay trong tasks.md.

6. **Xử lý lỗi khi thi công**:
   - Nếu một task (tuần tự hoặc `[P]`) thất bại → **retry tối đa 2 lần**: mỗi lần đọc lỗi cụ thể, điều chỉnh cách làm rồi thử lại, ghi lại lỗi + cách điều chỉnh của từng lần. Nếu lần retry thứ 2 vẫn là cùng lỗi gốc (không có cách điều chỉnh khác hợp lý) → dừng retry ngay, không thử thêm.
   - Nếu sau 2 lần vẫn thất bại:
     - Task tuần tự → dừng lại, báo lỗi cụ thể kèm log 2 lần retry, không tự ý bỏ qua sang task sau.
     - Task `[P]` → tiếp tục với các task song song khác đã thành công, báo cáo rõ task nào thất bại, log 2 lần retry và lý do.
   - Đề xuất bước khắc phục tiếp theo nếu không thể tiếp tục.

7. **Xác minh khi hoàn tất — bắt buộc có bằng chứng test, gộp theo hạng mục (không tạo file riêng cho từng task)**:
   - Xác nhận toàn bộ task bắt buộc đã được đánh dấu `[X]`.
   - Đối chiếu kết quả cài đặt với spec.md để đảm bảo đúng yêu cầu.
   - Viết **một file test case duy nhất** `.specify/specs/$1/evidence/testcases.md` gộp tất cả task có kiểm thử của hạng mục này: mỗi task một mục ngắn (tên task, input/expected/actual, pass/fail). Không tạo một file `.md` riêng cho mỗi task.
   - Chạy test. Với test chỉ có output dạng text (unit test, CLI) → nối log tổng kết (không toàn bộ log) vào cuối `evidence/testcases.md`, không tạo file `.log` riêng.
   - **Kiểm thử/chụp giao diện FE chạy trên trình duyệt bằng `agent-browser` ở chế độ headless** (môi trường cloud không có trình duyệt có giao diện, không dùng Chrome/Playwright thủ công). Lần đầu trong phiên chạy `agent-browser skills get core` và làm theo hướng dẫn (cách bật headless, cài nếu thiếu); mở app FE (`npm run dev`) cùng BE thật, thao tác theo test case, rồi chụp ảnh bằng chính `agent-browser`. Nếu `agent-browser` không chạy được sau 2 lần thử → ghi rõ lý do vào `evidence/testcases.md`, không bỏ qua im lặng.
   - Chỉ **chụp ảnh màn hình** khi kết quả thực sự cần xem trực quan (UI mới/thay đổi giao diện) và **tối đa 1-2 ảnh đại diện cho cả hạng mục** (ví dụ: 1 ảnh trạng thái thành công chính), lưu tại `.specify/specs/$1/evidence/result.png` — không chụp ảnh riêng cho từng task nhỏ hoặc cho test API/CLI không có giao diện.
   - Nếu một bước kiểm thử lỗi → áp dụng retry tối đa 2 lần như mục 6; nếu vẫn fail, ghi rõ trong `evidence/testcases.md` là FAIL + log các lần thử, không tự đánh dấu task đó `[X]`.
   - Báo cáo tổng kết cuối cùng: số task hoàn thành/tổng số, các file đã tạo/sửa, đường dẫn `evidence/testcases.md` (và `evidence/result.png` nếu có), các vấn đề còn tồn đọng (nếu có).

Nếu `tasks.md` chưa đầy đủ hoặc không tìm thấy pha nào hợp lệ, dừng lại và đề xuất chạy `/sora-task $1` để tạo lại danh sách task.
