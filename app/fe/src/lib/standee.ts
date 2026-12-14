import { qrSvgString } from '@/lib/qr'

export interface StandeeInput {
  tableName: string
  url: string
}

export interface StandeeHeader {
  brandName: string
  logoUrl: string
  branchName: string
}

const esc = (s: string) =>
  s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`)

/** Dựng HTML in: mỗi bàn một trang A6 (logo, chi nhánh, tên bàn, QR, hướng dẫn). */
export async function buildStandeeHtml(h: StandeeHeader, tables: StandeeInput[]): Promise<string> {
  const pages = await Promise.all(
    tables.map(
      async (t) => `<section>
${h.logoUrl ? `<img src="${esc(h.logoUrl)}" alt="">` : `<b>${esc(h.brandName)}</b>`}
<p>${esc(h.branchName)}</p><h1>${esc(t.tableName)}</h1>
<div class="qr">${await qrSvgString(t.url)}</div>
<p>Quét mã QR để xem thực đơn và gọi món</p></section>`,
    ),
  )
  return `<!doctype html><html><head><meta charset="utf-8"><title>Standee A6</title><style>
@page{size:A6;margin:0}body{margin:0;font-family:sans-serif;text-align:center}
section{width:105mm;height:148mm;box-sizing:border-box;padding:8mm;page-break-after:always;display:flex;flex-direction:column;align-items:center;justify-content:space-between}
img{max-height:16mm}h1{font-size:28pt;margin:0}p{margin:0}.qr svg{width:60mm;height:60mm}
</style></head><body>${pages.join('')}</body></html>`
}

/** Mở cửa sổ in của trình duyệt cho cả danh sách bàn. */
export async function printStandees(h: StandeeHeader, tables: StandeeInput[]) {
  const w = window.open('', '_blank')
  if (!w) throw new Error('popup-blocked')
  w.document.write(await buildStandeeHtml(h, tables))
  w.document.close()
  w.onload = () => w.print()
}
