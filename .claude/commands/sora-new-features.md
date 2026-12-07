---
description: Chạy song song /sora-new-feature cho một danh sách hạng mục trong docs/lo-trinh.md — mỗi hạng mục 1 agent trong 1 git worktree + nhánh riêng, tự commit/push/tạo PR, rồi tổng hợp kết quả báo người dùng
argument-hint: <mã-1> [mã-2] [mã-3] ...
allowed-tools: Read, Grep, Glob, Bash(git:*), Agent
model: claude-haiku-5-5
effort: low
---

## Đầu vào

```text
$ARGUMENTS
```

Danh sách **mã hạng mục** (dạng `N-01`, `A-05`, `RT-03`...) trong `docs/lo-trinh.md`, cách nhau bởi khoảng trắng. Mỗi mã sẽ được thi công **song song**, độc lập, bởi một agent riêng.

Lệnh này chỉ nhận mã hạng mục có sẵn trong `docs/lo-trinh.md`. Với tính năng ngoài lộ trình (mã tự chọn + mô tả), dùng `/sora-new-feature <mã> <mô-tả>` trực tiếp, không qua lệnh này.

## Vì sao cần lệnh riêng cho chạy song song

`/sora-new-feature` tự chặn chạy song song (xem mục "Không chạy song song" trong file đó) vì nhiều phiên chạy trên **cùng một checkout** sẽ cùng sửa `docs/lo-trinh.md` và có thể đụng file dùng chung (routes, migrations, seeder...). Lệnh này giải quyết bằng cách cho **mỗi hạng mục một git worktree + nhánh riêng, tách biệt hoàn toàn** khỏi nhánh hiện tại và khỏi các hạng mục khác — không có hai agent nào cùng sửa một working directory.

## Kiểm tra đầu vào

1. Nếu không truyền mã nào → dừng, báo lỗi: "Thiếu danh sách hạng mục. Cách dùng: `/sora-new-features <mã-1> [mã-2] [mã-3] ...`, ví dụ `/sora-new-features N-02 A-03 RT-01`."
2. Mỗi mã phải khớp dạng `<1-2 chữ viết hoa>-<2-3 số>` (ví dụ `N-01`). Mã sai dạng → loại khỏi danh sách, ghi vào danh sách lỗi.
3. Loại bỏ mã trùng lặp (giữ 1 lần, ghi chú đã loại trùng).
4. Đọc `docs/lo-trinh.md`, với từng mã còn lại:
   - Không tìm thấy dòng tương ứng → loại khỏi danh sách, ghi vào danh sách lỗi: "mã không có trong docs/lo-trinh.md".
   - Đã `✅` → loại khỏi danh sách, ghi: "đã xong".
   - Đã `🚧` → loại khỏi danh sách, ghi: "đang được thi công ở nơi khác".
   - Còn phụ thuộc chưa thỏa (theo quy tắc `✅`/`🚧 (hđ)`/`—` giống `/sora-new-feature`) — **kể cả khi phụ thuộc đó là một mã khác đang nằm trong chính danh sách batch này** (vì các agent chạy song song từ cùng một điểm xuất phát, không ai thấy kết quả của ai) → loại khỏi danh sách, ghi: "phụ thuộc <mã phụ thuộc> chưa thỏa".
5. Nếu có mã bị loại ở bước 2–4: hiển thị bảng lý do loại từng mã, rồi hỏi người dùng: tiếp tục chạy batch với **các mã còn hợp lệ**, hay dừng toàn bộ để sửa danh sách. Chỉ tiếp tục khi người dùng xác nhận.
6. Nếu sau khi loại không còn mã hợp lệ nào → dừng, báo không có hạng mục nào chạy được.
7. Nếu chỉ còn **đúng 1 mã** hợp lệ → hỏi người dùng có muốn dùng `/sora-new-feature <mã>` thông thường thay vì chạy qua cơ chế song song (không cần worktree cho 1 hạng mục đơn); chỉ tiếp tục theo lệnh này nếu người dùng vẫn muốn.
8. **Giới hạn kích thước batch**: nếu sau các bước loại ở trên còn **nhiều hơn 4 mã** hợp lệ → dừng, báo: "Batch có <n> hạng mục, vượt giới hạn 4 hạng mục/lần (để tránh tốn quá nhiều token và quá nhiều agent chạy đồng thời). Vui lòng chạy thành nhiều lượt `/sora-new-features`, tối đa 4 mã mỗi lượt." Gợi ý cách chia (ví dụ theo thứ tự danh sách người dùng truyền), không tự động chia và chạy nhiều lượt liên tiếp — mỗi lượt do người dùng gọi riêng.

## Quy trình thực hiện

Với danh sách mã đã xác nhận ở trên (gọi là `<mã-i>`, `<tên-hạng-mục-i>` lấy từ dòng tương ứng trong `docs/lo-trinh.md`):

1. **Tạo song song một agent cho mỗi `<mã-i>`**, dùng Agent tool với `isolation: "worktree"` (mỗi agent có working directory + nhánh git riêng, tự động tách khỏi nhánh hiện tại) và `run_in_background: true`. Gửi **toàn bộ** các lệnh Agent này trong **cùng một message** để thực sự chạy song song, không gọi lần lượt.

   Prompt cho mỗi agent (agent khởi tạo mới, không có ngữ cảnh hội thoại — phải viết đầy đủ):

   > Bạn đang làm việc trong một git worktree riêng cho hạng mục `<mã-i>` của dự án Sora Restaurant (app menu QR cho chuỗi quán). Đọc `CLAUDE.md` ở gốc repo trước khi làm gì khác.
   >
   > 1. Chạy lệnh `/sora-new-feature <mã-i> --batch` (dùng SlashCommand tool) và làm theo đúng quy trình của lệnh đó cho tới khi xong hoặc phải dừng. Cờ `--batch` nghĩa là: **không sửa `docs/lo-trinh.md` và `wiki/`**, chỉ ghi `.specify/specs/<mã-i>/wiki-note.md`; hạng mục nhỏ chạy chế độ gọn (plan + tasks một lượt). Chỉ đọc đoạn nghiệp vụ liên quan trong `docs/nghiep-vu.md` theo mã BR/mục được nhắc, không đọc cả file. Dòng lộ trình của hạng mục: `<dán nguyên dòng bảng của <mã-i>>`.
   > 2. Nếu lệnh dừng để hỏi người dùng làm rõ (ví dụ điểm `[CẦN LÀM RÕ]`, hoặc hỏi xác nhận tiếp tục): vì không có người dùng tương tác trực tiếp ở đây, **tự chọn phương án hợp lý/an toàn nhất** được gợi ý trong câu hỏi đó (ưu tiên phương án ít rủi ro, ít thay đổi phạm vi nhất), tiếp tục quy trình, và **ghi lại rõ quyết định đã tự chọn** để báo cáo lại.
   > 3. Nếu lệnh dừng vì lỗi kỹ thuật không tự phục hồi được sau retry theo quy trình riêng của nó → dừng lại, không cố sửa thêm ngoài quy trình đó, ghi nhận lỗi cụ thể.
   > 4. Nếu worktree có bất kỳ thay đổi nào (file mới/sửa) sau bước 1–3:
   >    a. Chạy `/sora-git-commit hoàn thành hạng mục <mã-i>` (dùng SlashCommand tool) để commit theo đúng convention của dự án. **Tuyệt đối không thêm** dòng `Co-Authored-By`, `Claude-Session`, footer "Generated by..." hay bất kỳ dòng attribution AI nào vào **commit message** — đây là quy tắc riêng, bắt buộc của `/sora-git-commit`, không được ghi đè ở bước này.
   >    b. Nếu nhánh hiện tại của worktree chưa có dạng `feature/<mã-i>`, đổi tên bằng `git branch -m feature/<mã-i>` (chỉ đổi nhánh cục bộ của worktree này).
   >    c. `git push -u origin feature/<mã-i>`.
   >    d. Tạo PR bằng REST (GraphQL thường bị chặn nên **không dùng `gh pr create`**): `gh api repos/<owner>/<repo>/pulls -f base=main -f head=feature/<mã-i> -f title="[<mã-i>] <tên hạng mục>" -f body="..." --jq '{number, html_url}'` (lấy `<owner>/<repo>` từ `git remote get-url origin`) — **luôn thêm `--jq '{number, html_url}'`** (hoặc field tương đương) để không nạp nguyên JSON đầy đủ của PR (owner, permissions, mọi URL liên quan...) vào context, chỉ cần số PR và link; nội dung body tóm tắt: hạng mục, phạm vi, trạng thái từng bước, đường dẫn bằng chứng test (`.specify/specs/<mã-i>/evidence/`), và các quyết định tự chọn ở bước 2 (nếu có). Theo template PR của repo nếu có. Quy tắc "không attribution" ở mục a **chỉ áp dụng cho commit message**, không áp dụng cho PR — kết thúc **body của PR** (không phải commit message) bằng:
   >       ```
   >       ---
   >       _Generated by [Claude Code](https://claude.com/claude-code)_
   >       ```
   > 5. Nếu không có thay đổi gì (ví dụ dừng ngay từ đầu) → không commit/push/PR, chỉ ghi lý do dừng.
   > 6. Trả về **báo cáo ngắn** (không kể lại toàn bộ log) gồm: mã hạng mục, trạng thái cuối (✅ xong và đã tạo PR / ⚠️ dừng cần người dùng xem lại / ❌ lỗi kỹ thuật), tên nhánh, link PR (nếu có), các quyết định tự chọn đã đưa ra ở bước 2 (nếu có), và tóm tắt ngắn task đã hoàn thành.

2. **Chờ tất cả agent hoàn tất** (nhận đủ thông báo hoàn thành cho mọi `<mã-i>` đã gửi ở bước 1). Không tự ý coi là xong khi mới có một phần agent báo về; không chủ động thăm dò/poll — chỉ xử lý khi có thông báo.

3. **Gom wiki và lộ trình một lần** (các agent chạy `--batch` nên chưa đụng `wiki/` và `docs/lo-trinh.md`). Với các hạng mục có trạng thái ✅:
   - `git fetch origin`, rồi đọc `.specify/specs/<mã>/wiki-note.md` của từng nhánh bằng `git show origin/feature/<mã>:.specify/specs/<mã>/wiki-note.md`.
   - Tạo một worktree/nhánh riêng `chore/batch-<các-mã>` từ `main`; chạy skill `sora-wiki` **một lần** để ingest tất cả note (cập nhật `index.md`, `log.md`, `trang-thai-code`, `lo-trinh-trien-khai` đúng một lượt); trong `docs/lo-trinh.md` đổi `<mã>` → `✅ <mã>` và tick checklist mục 10 cho các mã đã xong.
   - Commit bằng `/sora-git-commit`, push, tạo PR bằng REST như trên (title `[batch] Cập nhật wiki và lộ trình: <các-mã>`). Không tự merge.
   - Bỏ qua bước này nếu không có hạng mục nào ✅.

   Ngoài bước 3 này, repo ở nhánh hiện tại (nơi người dùng chạy lệnh) **không bị đổi gì**.

## Tổng hợp kết quả

Sau khi toàn bộ agent đã báo về, trình bày cho người dùng:

1. **Bảng tổng hợp**:

   | Mã | Hạng mục | Trạng thái | Nhánh | PR |
   |----|----------|------------|-------|----|
   | ... | ... | ✅/⚠️/❌ | `feature/<mã>` | link hoặc "—" |

2. **Các hạng mục bị loại trước khi chạy** (từ bước kiểm tra đầu vào), kèm lý do.
3. **Các quyết định tự chọn** mà từng agent đã đưa ra khi gặp điểm cần làm rõ — nhắc người dùng xem lại trong PR tương ứng trước khi merge.
4. **Cảnh báo merge**: các PR hạng mục không sửa `docs/lo-trinh.md` và `wiki/` (đã gom vào PR `[batch]` ở bước 3), nên ít xung đột; vẫn có thể xung đột ở file code dùng chung (`routes`, `mod.rs`, tiền tố migration trùng). Merge PR hạng mục trước, PR `[batch]` sau cùng. Không tự động merge PR nào.
4. Danh sách worktree đã tạo (đường dẫn, nhánh) để người dùng dọn (`git worktree remove`) sau khi PR tương ứng đã merge hoặc không cần nữa — worktree không có thay đổi gì sẽ được dọn tự động.
5. **Dọn evidence cũ** (giảm dung lượng `.specify/specs/`): định kỳ, với các hạng mục đã `✅` **và** đã merge vào `main` từ ít nhất một batch trước, có thể xóa `evidence/*.png` (giữ `evidence/testcases.md`) vì ảnh chỉ cần cho lúc review PR — không tự động xóa trong lượt chạy hiện tại, chỉ đề xuất và thực hiện khi người dùng xác nhận trong một PR dọn dẹp riêng (`chore/cleanup-evidence`).
