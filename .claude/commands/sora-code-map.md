---
description: Sinh lại docs/code-map.md — bản đồ đường dẫn file theo thư mục, dùng để tra nhanh thay cho Glob/Grep khi cần biết "có file gì trong module X"
allowed-tools: Bash(./scripts/gen-code-map.sh), Bash(git:*)
---

Chạy `./scripts/gen-code-map.sh` để sinh lại `docs/code-map.md`.

Nếu file thay đổi (`git diff --stat docs/code-map.md` không rỗng): commit bằng đúng quy ước của dự án (tiếng Việt, không dòng attribution AI) — ví dụ subject "Cập nhật code-map.md" — không tự push trừ khi người dùng yêu cầu.

Nếu không đổi gì: báo "code-map.md đã khớp hiện trạng, không có gì để commit".
