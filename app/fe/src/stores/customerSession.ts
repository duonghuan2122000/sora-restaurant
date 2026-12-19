import { defineStore } from 'pinia'
import { ref } from 'vue'
import { ApiError, api } from '@/lib/api'

export interface ScanResult {
  branch: { id: number; code: string; name: string }
  table: { id: number; name: string }
  session: { token: string; status: string }
  joined: boolean
}

const KEY = 'sora-customer-session'

/** Thông báo thân thiện cho từng mã lỗi quét QR của F-02 (BR-15). */
export const scanErrorMessages: Record<string, string> = {
  invalid_qr_token: 'Mã QR không hợp lệ hoặc đã bị thay. Vui lòng gọi nhân viên để được hỗ trợ.',
  table_inactive: 'Bàn này hiện chưa mở phục vụ. Vui lòng gọi nhân viên để được hỗ trợ.',
  branch_unavailable: 'Quán đang tạm nghỉ, hiện chưa nhận gọi món. Xin lỗi vì sự bất tiện này.',
  network_error: 'Không kết nối được mạng. Vui lòng kiểm tra kết nối rồi thử lại.',
}

function restore(): ScanResult | null {
  try {
    const raw = sessionStorage.getItem(KEY)
    return raw ? (JSON.parse(raw) as ScanResult) : null
  } catch {
    return null
  }
}

export const useCustomerSessionStore = defineStore('customerSession', () => {
  const current = ref<ScanResult | null>(restore())

  /** Quét QR: nhận kết quả (mở/tham gia phiên) và lưu cho tab hiện tại; lỗi được ném lại cho view. */
  async function scan(token: string): Promise<ScanResult> {
    const result = await api<ScanResult>(`/customer/scan/${encodeURIComponent(token)}`, {
      method: 'POST',
    })
    current.value = result
    persist()
    return result
  }

  function persist() {
    try {
      sessionStorage.setItem(KEY, JSON.stringify(current.value))
    } catch {
      // Chế độ riêng tư có thể chặn lưu trữ; phiên vẫn dùng được trong bộ nhớ.
    }
  }

  /** RT-07: bàn đã đóng — lưu lại để tải lại trang vẫn thấy "Cảm ơn quý khách" (BR-06). */
  function close() {
    if (!current.value) return
    current.value.session.status = 'closed'
    persist()
  }

  /** RT-07: phiên chuyển sang bàn khác; token giữ nguyên. */
  function moveTo(table: ScanResult['table']) {
    if (!current.value) return
    current.value.table = table
    persist()
  }

  return { current, scan, close, moveTo }
})

/** Câu thông báo cho khách từ lỗi quét; mã lạ rơi về thông báo chung của API. */
export function scanErrorMessage(e: unknown): string {
  if (e instanceof ApiError) return scanErrorMessages[e.code] ?? e.message
  return 'Đã có lỗi xảy ra, vui lòng thử lại.'
}
