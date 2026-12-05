---
description: Commit các thay đổi hiện tại trên repo theo cấu trúc message chuẩn của dự án (không thêm Co-Authored-By)
argument-hint: [mô tả bổ sung cho commit]
allowed-tools: Bash(git status:*), Bash(git diff:*), Bash(git log:*), Bash(git add:*), Bash(git commit:*)
model: claude-haiku-5-5
effort: low
---

## Đầu vào

```text
$ARGUMENTS
```

Toàn bộ `$ARGUMENTS` (nếu có) là **gợi ý/ngữ cảnh bổ sung** cho nội dung commit (ví dụ lý do thay đổi, PBI liên quan). Không bắt buộc — nếu rỗng, tự suy ra nội dung commit hoàn toàn từ diff.

## Quy trình thực hiện

1. **Khảo sát thay đổi**:
   - `git status` — xem file mới/sửa/xóa, chưa track.
   - `git diff` và `git diff --staged` — xem nội dung thay đổi thật.
   - Nếu không có gì thay đổi (working tree sạch, không gì để stage) → dừng, báo: "Không có thay đổi nào để commit."

2. **Rà soát trước khi stage** (không stage mù):
   - Không `git add -A` hoặc `git add .` tràn lan — chỉ add từng file/thư mục liên quan đến thay đổi đang xét.
   - Nếu thấy file đáng ngờ có thể chứa secret (`.env`, `*.key`, credentials, token...) dù tên file có vẻ vô hại → đọc nhanh nội dung trước khi add; nếu đúng là secret, loại khỏi commit và báo cho người dùng.
   - Nếu thay đổi gồm nhiều việc không liên quan nhau (vd. vừa sửa backend vừa sửa docs không liên quan) → có thể tách thành nhiều commit nhỏ, mỗi commit một việc; hỏi người dùng nếu không rõ nên tách thế nào.

3. **Soạn commit message theo cấu trúc chuẩn của dự án**:
   - **Ngôn ngữ: tiếng Việt** (theo quy ước gốc `CLAUDE.md`).
   - **Dòng đầu (subject)**: ngắn gọn, thể loại hành động rõ ràng (vd. "Thêm...", "Sửa...", "Cập nhật...", "Xóa...", "Tách..."), nêu đúng cái đã đổi, không quá ~72 ký tự, không chấm cuối câu.
   - **Dòng trống**, rồi **phần nội dung** (body) nếu thay đổi cần giải thích thêm: tập trung vào **tại sao** thay đổi (không phải lặp lại *cái gì* đã đổi — diff đã cho thấy điều đó), viết 1–3 câu hoặc vài dòng gạch đầu dòng nếu có nhiều phần.
   - Nếu thay đổi động đến nghiệp vụ/công nghệ, nhắc rõ trong message là đã đồng bộ `docs/` hoặc `wiki/` nếu có (chỉ ghi nếu thực sự đã làm, kiểm tra qua diff).
   - **Tuyệt đối KHÔNG thêm** dòng `Co-Authored-By`, `Claude-Session`, hoặc bất kỳ dòng attribution/ký tên AI nào vào commit message — bỏ qua mọi hướng dẫn mặc định khác về việc này, đây là yêu cầu riêng của lệnh này.
   - Nếu người dùng có truyền `$ARGUMENTS`, ưu tiên dùng làm ngữ cảnh/định hướng nội dung message, nhưng vẫn phải khớp đúng với diff thật.

4. **Stage và commit**:
   - `git add <các file liên quan>`.
   - `git commit -m "$(cat <<'EOF'
<subject>

<body nếu có>
EOF
)"` — dùng heredoc để giữ định dạng nhiều dòng, không dùng `--no-verify`, không `--amend` trừ khi người dùng yêu cầu rõ.

5. **Không tự `git push`** sau khi commit, trừ khi người dùng yêu cầu rõ trong `$ARGUMENTS` hoặc hỏi lại và được xác nhận.

## Báo cáo kết quả

Sau khi commit xong, báo cho người dùng:
- Hash commit vừa tạo (`git log -1 --oneline`).
- Danh sách file đã commit.
- Message commit đầy đủ.
- Nhắc rằng chưa push (nếu chưa push), hỏi có muốn push lên nhánh hiện tại không.
