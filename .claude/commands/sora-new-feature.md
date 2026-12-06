---
description: Chạy lần lượt sora-spec → sora-plan → sora-task → sora-implement cho một hạng mục trong docs/lo-trinh.md (tự chọn hạng mục kế tiếp nếu không truyền), sau đó cập nhật wiki và đánh dấu xong trong docs/lo-trinh.md
argument-hint: [mã-hạng-mục | mã-tự-chọn mô-tả-tính-năng]
allowed-tools: SlashCommand, Skill, Read, Write, Edit, Glob, Grep, Bash
model: claude-haiku-5-5
effort: low
---

## Đầu vào

```text
$ARGUMENTS
```

Có ba cách gọi. Mã PBI dùng cho `/sora-spec`, `/sora-plan`, `/sora-task`, `/sora-implement` **chính là mã hạng mục** (không còn là số thứ tự riêng):

- **Không truyền gì** → tự chọn hạng mục kế tiếp trong `docs/lo-trinh.md`, dùng mã của hạng mục đó làm mã PBI.
- **Mã hạng mục có trong `docs/lo-trinh.md`** (dạng `N-01`, `A-05`, `RT-03`…) → làm đúng hạng mục đó, dùng mã này làm mã PBI.
- **Mã tự chọn không có trong `docs/lo-trinh.md`** (cùng dạng `<1-2 chữ viết hoa>-<2-3 số>`, ví dụ `X-01`) **+ mô tả** → làm tính năng ngoài lộ trình, dùng mã tự chọn làm mã PBI, bỏ qua bước chọn từ `docs/lo-trinh.md` và bước 6.

## Chế độ chạy (tiết kiệm token)

- **`--batch`** (cờ tùy chọn trong đầu vào, do `/sora-new-features` truyền cho các agent song song; bỏ cờ khỏi mã/mô tả trước khi xử lý): **không đụng file dùng chung** — không sửa `docs/lo-trinh.md` (kể cả đổi `🚧`/`✅` và checklist mục 10), không chạy skill `sora-wiki`, không sửa `wiki/`. Thay vào đó, ở bước 5 ghi `.specify/specs/<mã>/wiki-note.md` (≤ 25 dòng: đã làm gì, file code chính, quyết định/quy tắc mới, trang wiki nên cập nhật). Việc wiki và lộ trình do `/sora-new-features` làm một lần sau khi các agent xong, tránh xung đột merge và đọc lại tài liệu nhiều lần. Sửa `docs/nghiep-vu.md` / `docs/yeu-cau-phi-chuc-nang.md` khi nghiệp vụ/công nghệ đổi vẫn làm trong PR của hạng mục (chỉ sửa đúng mục liên quan).
- **Chế độ gọn** (mặc định khi hạng mục theo lộ trình có cột Giờ ≤ 3 và spec không còn `[CẦN LÀM RÕ]`): sau `/sora-spec`, **không** gọi `/sora-plan` và `/sora-task` riêng. Thay vào đó đọc `spec.md` một lần và viết trong cùng một lượt:
  - `plan.md` ngắn (≤ 30 dòng): file sẽ thêm/sửa, quyết định kỹ thuật chính, điểm rủi ro/BR liên quan;
  - `tasks.md` đúng định dạng của `/sora-task` (`- [ ] T001 [P?] mô tả kèm đường dẫn file`, T00n tuần tự, có task test và task chụp bằng chứng) để `/sora-implement` đọc được như bình thường.
  Chỉ chạy đủ `/sora-plan` và `/sora-task` riêng khi hạng mục **thực sự chạm nhiều làn (BE+FE)** hoặc còn điểm cần làm rõ — không chỉ dựa vào cột Giờ (một hạng mục Giờ cao nhưng chỉ 1 làn, nghiệp vụ đơn giản vẫn nên dùng chế độ gọn).
- Khi chạy test/build, chỉ đưa vào ngữ cảnh phần kết quả (ví dụ `... 2>&1 | tail -40`, hoặc ghi log ra `.specify/specs/<mã>/evidence/` rồi trích dòng tổng kết); chỉ xem toàn bộ log khi có lỗi.

## Cách đọc `docs/lo-trinh.md`

- Hạng mục là các dòng bảng có cột đầu là mã dạng `X-nn` (mục 3–7 của file). Các cột: Mã · Hạng mục · Phạm vi · Giờ · Phụ thuộc · Tiêu chí xong. Bảng "Giai đoạn 2 và 3" không có mã → không chọn.
- Trạng thái ghi ngay trong ô Mã:
  - `N-01` — chưa làm
  - `🚧 N-01` — đang làm (đã có thư mục spec)
  - `✅ N-01` — đã xong (implement + test qua)
- Một phụ thuộc **đã thỏa** khi hạng mục đó là `✅`. Phụ thuộc ghi kèm `(hđ)` (chỉ cần hợp đồng API) thỏa khi hạng mục đó là `✅` hoặc `🚧`. Phụ thuộc `—` là không có.

## Không chạy song song

`/sora-new-feature` chỉ làm **một hạng mục tại một thời điểm** trên toàn repo — không chạy song song nhiều phiên cho nhiều hạng mục khác nhau, vì cả hai sẽ cùng sửa `docs/lo-trinh.md` và có thể cùng đụng các file dùng chung (routes, migrations, seeder...) theo mục 1 của file đó.

Trước khi làm bước "Xác định hạng mục cần làm", quét toàn bộ `docs/lo-trinh.md` tìm dòng đang `🚧 <mã khác>`:

- Nếu có và mã đó **khác** mã đang được yêu cầu (hoặc không truyền mã) → dừng ngay, báo: "Hạng mục `<mã khác>` đang được thi công (🚧). Không chạy `/sora-new-feature` song song cho hạng mục khác — hoàn tất hoặc dừng hạng mục đó trước." Không tự chọn hạng mục kế tiếp, không tạo PBI mới.
- Nếu có và mã đó **chính là** mã đang được yêu cầu → đây là tiếp tục hạng mục đang làm, xử lý theo nhánh "Đã 🚧" ở bước 1 dưới đây như bình thường.
- Mã PBI kèm mô tả tính năng ngoài lộ trình (nhánh thứ ba của "Đầu vào") không đụng `docs/lo-trinh.md` nên không bị chặn bởi quy tắc này, nhưng vẫn không chạy cùng lúc với một phiên khác đang thi công hạng mục lộ trình — nếu phát hiện `🚧` của hạng mục khác, báo cho người dùng biết trước khi tiếp tục để họ quyết định.

## Xác định hạng mục cần làm

1. **Có mã hạng mục, và mã đó có trong `docs/lo-trinh.md`** → tìm dòng có mã đó.
   - Không tìm thấy → coi là mã tự chọn ngoài lộ trình, chuyển sang nhánh 3 (cần có mô tả tính năng kèm theo, nếu không có thì dừng và báo thiếu mô tả).
   - Đã `✅` → dừng, báo hạng mục đã xong.
   - Đã `🚧` → hỏi người dùng có muốn tiếp tục hạng mục đang làm không (dùng lại spec cũ, xem bước 4), chỉ chạy tiếp khi được đồng ý.
   - Còn phụ thuộc chưa thỏa → liệt kê các phụ thuộc đó và hỏi người dùng có muốn làm tiếp không.
2. **Không truyền gì** → duyệt các dòng hạng mục theo thứ tự xuất hiện trong file, chọn dòng **đầu tiên** chưa đánh dấu (không `✅`, không `🚧`) mà mọi phụ thuộc đều đã thỏa.
   - Nếu mọi hạng mục đều `✅` → dừng, báo: "Đã hoàn thành mọi hạng mục trong docs/lo-trinh.md."
   - Nếu còn hạng mục nhưng không cái nào đủ phụ thuộc → dừng, liệt kê các hạng mục `🚧` đang chặn.
3. **Mã tự chọn ngoài lộ trình + mô tả**: dùng chính mã người dùng truyền làm **mã PBI**, không gán số riêng. Nếu `.specify/specs/<mã>/spec.md` đã tồn tại, `/sora-spec` ở bước 1 của quy trình sẽ tự hỏi cập nhật/ghi đè hay dừng — không cần xử lý thêm ở đây.
4. **Mô tả tính năng** truyền cho `/sora-spec` (chỉ khi làm theo hạng mục lộ trình, nhánh 1/2) gồm:
   - Dòng đầu: `Hạng mục lộ trình <mã>: <tên hạng mục>`.
   - Phạm vi (BE/FE/BE+FE), ước lượng giờ, phụ thuộc, tiêu chí xong — lấy nguyên từ dòng bảng.
   - Ghi chú: "Phạm vi chỉ gồm đúng hạng mục này, phải làm xong dưới 4 giờ; xem 'Mục lục nhanh' đầu docs/nghiep-vu.md để xác định đúng mục/BR liên quan, chỉ đọc đoạn đó, không đọc cả file trừ khi hạng mục chạm nhiều mục cùng lúc."
   - Yêu cầu ghi dòng `**Hạng mục lộ trình**: <mã>` ngay dưới `**Mã PBI**` trong spec.md.
5. Khi làm theo hạng mục lộ trình (nhánh 1/2) và **không có `--batch`**: đổi ô Mã của dòng đó thành `🚧 <mã>` trong `docs/lo-trinh.md` (nếu chưa), rồi thông báo: "Chọn từ docs/lo-trinh.md: `<mã> — <tên hạng mục>` → mã PBI `<mã>`." trước khi chạy tiếp.

## Kiểm tra đầu vào

Sau bước trên, nếu vẫn không có mã PBI hợp lệ (dạng `<1-2 chữ viết hoa>-<2-3 số>`, ví dụ `N-01`) → dừng, báo lỗi:
> "Thiếu hoặc sai đầu vào. Cách dùng: `/sora-new-feature` (tự chọn từ docs/lo-trinh.md), `/sora-new-feature <mã-hạng-mục>`, hoặc `/sora-new-feature <mã-tự-chọn> <mô-tả-tính-năng>`."

## Quy trình thực hiện

Chạy tuần tự. **Retry từng bước tối đa 2 lần** nếu bước đó báo lỗi (lỗi kỹ thuật: command/tool thất bại, không phải lỗi "cần người dùng làm rõ"):

- Giữa mỗi lần retry, đọc lỗi cụ thể và thử điều chỉnh (ví dụ sửa input, tạo lại file thiếu) trước khi gọi lại bước đó.
- Nếu lần retry thứ 2 báo **lỗi giống lần đầu** (cùng nguyên nhân, không có cách điều chỉnh khác hợp lý) → dừng ngay, không retry thêm, coi như đã hết cách tự phục hồi.
- Ghi lại mỗi lần thử: lần thứ mấy, lỗi gặp phải, cách đã điều chỉnh.
- Nếu sau 2 lần vẫn lỗi → **dừng toàn bộ quy trình**, báo cáo cho người dùng: bước nào lỗi, log 2 lần retry (lỗi + cách đã thử ở mỗi lần), và không tự chuyển sang bước tiếp theo. Giữ nguyên `🚧` trong docs/lo-trinh.md.
- Nếu bước báo "cần người dùng làm rõ" (ví dụ spec còn điểm `[CẦN LÀM RÕ]`) → dừng ngay, không retry, hỏi người dùng.

Các bước:

1. `/sora-spec <mã-pbi> <mô-tả-tính-năng>` (`<mã-pbi>` = mã hạng mục lộ trình hoặc mã tự chọn, theo phần "Xác định hạng mục cần làm")
2. `/sora-plan <mã-pbi>` — **bỏ qua ở chế độ gọn** (xem "Chế độ chạy")
3. `/sora-task <mã-pbi>` — **bỏ qua ở chế độ gọn** (plan.md + tasks.md đã viết một lượt)
4. `/sora-implement <mã-pbi>` (bước này đã bao gồm yêu cầu chụp ảnh kết quả test + file test case làm bằng chứng, xem `/sora-implement`)
5. **Cập nhật knowledge-base** (với `--batch`: chỉ ghi `wiki-note.md`, xem "Chế độ chạy"): gọi skill `sora-wiki` để ingest kết quả tính năng vừa làm (spec.md, plan.md, tasks.md, bằng chứng test và các thay đổi code chính) vào wiki dự án — coi các file này là nguồn mới cần ingest, tạo/cập nhật page liên quan, cập nhật `index.md` và `log.md`. Nếu project chưa có wiki, để skill tự hỏi bootstrap; không tự bỏ qua bước này.
6. **Cập nhật docs/lo-trinh.md** (chỉ khi làm theo hạng mục lộ trình; **bỏ qua hoàn toàn với `--batch`**, `/sora-new-features` sẽ làm): khi đã implement xong và mọi kiểm tra trong mục "Trước khi báo xong" của `CLAUDE.md` đều qua, đổi ô Mã từ `🚧 <mã>` thành `✅ <mã>`. Không đánh `✅` khi còn task/test chưa qua.
   - Nếu khi làm phát hiện hạng mục vượt 4 giờ và đã tách nhỏ (theo nguyên tắc ở mục 1 của docs/lo-trinh.md) → thêm các dòng `<mã>a`, `<mã>b`… ngay dưới dòng gốc, đánh dấu phần đã xong, ghi chú ngắn ở cột Tiêu chí xong.
   - Nếu làm thay đổi nghiệp vụ hoặc công nghệ → cập nhật `docs/nghiep-vu.md` / `docs/yeu-cau-phi-chuc-nang.md` cho khớp.
   - Đồng bộ mục "10. Checklist tiến độ thi công" ở cuối file: tick `- [ ]` thành `- [x]` cho đúng dòng `<mã>` (và bỏ hậu tố "🚧 (đang làm)" nếu có). Nếu vừa tách nhỏ hạng mục ở trên, thêm dòng checkbox tương ứng cho `<mã>a`, `<mã>b`… vào đúng mục làn.

Sau khi cả 6 bước hoàn tất, báo cáo tóm tắt: hạng mục lộ trình (mã PBI + tên), đường dẫn `.specify/specs/<mã-pbi>/`, trạng thái từng bước (spec, plan, tasks, implement, wiki, lộ trình), bằng chứng test (đường dẫn ảnh + file test case), và hạng mục kế tiếp đủ điều kiện làm trong docs/lo-trinh.md.
