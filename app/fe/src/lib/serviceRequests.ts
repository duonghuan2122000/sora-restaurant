// Khách gọi nhân viên (G-02).
// Giả định theo hợp đồng G-01: POST /api/customer/sessions/{token}/service-requests
// body { type: 'call_staff'|'need_item'|'other', note? (≤500) } → { id, type, note, status };
// lỗi: duplicate_request (409), request_cooldown (429), too_many_requests (429), session_closed (409),
// invalid_session_token (404). Thông báo hiển thị lấy từ `serviceRequestError`, không dựa vào message BE.
import { ApiError, api } from '@/lib/api'

export type RequestType = 'call_staff' | 'need_item' | 'other'

export interface ServiceRequest {
  id: number
  type: RequestType
  note: string | null
  status: string
}

export const NOTE_MAX = 500

export const requestOptions: { type: RequestType; label: string }[] = [
  { type: 'call_staff', label: 'Gọi phục vụ' },
  { type: 'need_item', label: 'Xin thêm đá/khăn/chén' },
  { type: 'other', label: 'Khác' },
]

export function sendServiceRequest(token: string, type: RequestType, note?: string): Promise<ServiceRequest> {
  const trimmed = note?.trim()
  return api<ServiceRequest>(`/customer/sessions/${encodeURIComponent(token)}/service-requests`, {
    method: 'POST',
    body: JSON.stringify({ type, note: trimmed ? trimmed : undefined }),
  })
}

const errorMessages: Record<string, string> = {
  duplicate_request: 'Yêu cầu này đã được gửi, nhân viên sẽ tới ngay.',
  request_cooldown: 'Bạn vừa gửi yêu cầu này, vui lòng chờ ít giây rồi thử lại.',
  too_many_requests: 'Bạn thao tác quá nhanh, vui lòng thử lại sau ít phút.',
  session_closed: 'Bàn đã được đóng, không gửi thêm yêu cầu được.',
  invalid_session_token: 'Phiên không còn hiệu lực, vui lòng quét lại mã QR.',
  network_error: 'Không kết nối được mạng. Vui lòng thử lại.',
}

export function serviceRequestError(e: unknown): string {
  if (e instanceof ApiError) return errorMessages[e.code] ?? e.message
  return 'Đã có lỗi xảy ra, vui lòng thử lại.'
}
