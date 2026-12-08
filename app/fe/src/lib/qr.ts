import QRCode from 'qrcode'

export const qrSvgString = (url: string): Promise<string> =>
  QRCode.toString(url, { type: 'svg', margin: 2 })

export const qrPngDataUrl = (url: string): Promise<string> =>
  QRCode.toDataURL(url, { margin: 2, width: 512 })

/** Tải QR về máy: `qr-<tên bàn>.png|svg`. */
export async function downloadQr(url: string, tableName: string, format: 'png' | 'svg') {
  const href =
    format === 'png'
      ? await qrPngDataUrl(url)
      : URL.createObjectURL(new Blob([await qrSvgString(url)], { type: 'image/svg+xml' }))
  const a = document.createElement('a')
  a.href = href
  a.download = `qr-${tableName}.${format}`
  a.click()
  if (format === 'svg') URL.revokeObjectURL(href)
}
