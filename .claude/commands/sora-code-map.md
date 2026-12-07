---
description: Sinh lại docs/code-map.md — bản đồ đường dẫn file theo thư mục. Chỉ dùng khi đã lạc hướng cấu trúc repo (2-3 lượt Glob chưa tìm ra module), KHÔNG phải bước mặc định trước mỗi lần tìm file
allowed-tools: Bash(./scripts/gen-code-map.sh), Bash(git:*)
---

Chạy `./scripts/gen-code-map.sh` để sinh lại `docs/code-map.md`.

Nếu file thay đổi (`git diff --stat docs/code-map.md` không rỗng): commit bằng đúng quy ước của dự án (tiếng Việt, không dòng attribution AI) — ví dụ subject "Cập nhật code-map.md" — không tự push trừ khi người dùng yêu cầu.

Nếu không đổi gì: báo "code-map.md đã khớp hiện trạng, không có gì để commit".
