/** Bỏ dấu tiếng Việt + hạ chữ thường để so khớp tìm món ("bun bo" khớp "Bún bò"). */
export function foldVietnamese(s: string): string {
  return s
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .replace(/đ/gi, 'd')
    .toLowerCase()
    .trim()
}

/** Khớp khi mọi từ của truy vấn (đã bỏ dấu) đều xuất hiện trong tên món; truy vấn rỗng khớp tất cả. */
export function matchesQuery(name: string, query: string): boolean {
  const q = foldVietnamese(query)
  if (!q) return true
  const n = foldVietnamese(name)
  return q.split(/\s+/).every((w) => n.includes(w))
}
