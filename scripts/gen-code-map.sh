#!/bin/bash
# Sinh docs/code-map.md: danh sách file theo thư mục, mỗi file 1 dòng.
# Mục đích: tránh phải Glob/Grep để "xem có file gì trong thư mục X" mỗi lần
# implement/test — đọc file tổng hợp này trước (xem CLAUDE.md gốc).
set -euo pipefail
cd "$(dirname "$0")/.."

out=docs/code-map.md
dirs=(
  app/be/src
  app/be/database/migrations
  app/be/database/seeders
  app/be/tests
  app/fe/src
)

{
  echo "# Bản đồ code (tự sinh — không sửa tay)"
  echo
  echo "Sinh bởi \`scripts/gen-code-map.sh\`. Chạy lại sau khi thêm/xóa file để cập nhật."
  echo "Dùng để tra nhanh đường dẫn file theo thư mục/module **trước khi Glob/Grep tìm theo tên**;"
  echo "vẫn cần Grep khi tìm theo nội dung/symbol bên trong file."
  echo
  for d in "${dirs[@]}"; do
    [ -d "$d" ] || continue
    echo "## \`$d/\`"
    echo
    find "$d" -maxdepth 1 -type f \( -name "*.rs" -o -name "*.ts" -o -name "*.vue" \) \
      | sort | sed "s#^#- \`#; s#\$#\`#"
    for sub in "$d"/*/; do
      [ -d "$sub" ] || continue
      name=$(basename "$sub")
      echo
      echo "### \`$d/$name/\`"
      echo
      find "$sub" -type f \( -name "*.rs" -o -name "*.ts" -o -name "*.vue" \) \
        | sort | sed "s#^#- \`#; s#\$#\`#"
    done
    echo
  done
} > "$out"

echo "Đã sinh $out ($(wc -l < "$out") dòng)"
