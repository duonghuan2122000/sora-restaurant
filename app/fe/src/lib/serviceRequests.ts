// Khách gọi nhân viên (G-02).
// Giả định theo hợp đồng G-01: POST /api/customer/sessions/{token}/service-requests
// body { type: 'call_staff'|'need_item'|'other', note? (≤500) } → { id, type, note, status };
// lỗi: duplicate_request (409), request_cooldown (429), too_many_requests (429), session_closed (409),
// invalid_session_token (404). Thông báo hiển thị lấy từ `serviceRequestError`, không dựa vào message BE.
import { ApiError, api, web } from '@/lib/api'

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

// --- Nhân viên xử lý yêu cầu (G-03) ---
// Hợp đồng: GET /branches/{b}/service-requests → yêu cầu đang mở (pending/acknowledged) của phiên open;
// POST .../{id}/acknowledge → pending → acknowledged; POST .../{id}/resolve → pending|acknowledged → resolved.
export type RequestStatus = 'pending' | 'acknowledged' | 'resolved' | 'cancelled'

export interface StaffServiceRequest {
  id: number
  session_id: number
  table_name: string
  type: RequestType
  note: string | null
  status: RequestStatus
  created_at: string
  handled_by: number | null
  handled_by_name: string | null
}

export interface HandledRequest {
  id: number
  status: RequestStatus
  handled_by: number
  handled_at: string | null
}

export const REQUEST_STATUS_LABEL: Record<RequestStatus, string> = {
  pending: 'Chờ xử lý',
  acknowledged: 'Đã tiếp nhận',
  resolved: 'Đã xử lý',
  cancelled: 'Đã hủy',
}

export const requestTypeLabel = (type: RequestType) =>
  requestOptions.find((o) => o.type === type)?.label ?? type

export const fetchServiceRequests = (branchId: number) =>
  web<StaffServiceRequest[]>(`/branches/${branchId}/service-requests`)

export const acknowledgeServiceRequest = (branchId: number, id: number) =>
  web<HandledRequest>(`/branches/${branchId}/service-requests/${id}/acknowledge`, { method: 'POST' })

export const resolveServiceRequest = (branchId: number, id: number) =>
  web<HandledRequest>(`/branches/${branchId}/service-requests/${id}/resolve`, { method: 'POST' })

const staffErrorMessages: Record<string, string> = {
  request_not_pending: 'Yêu cầu đã được tiếp nhận hoặc đã xử lý.',
  request_resolved: 'Yêu cầu đã được xử lý xong.',
  session_closed: 'Phiên bàn đã đóng.',
  not_found: 'Không tìm thấy yêu cầu.',
}

export function staffRequestError(e: unknown): string {
  if (e instanceof ApiError) return staffErrorMessages[e.code] ?? e.message
  return 'Đã có lỗi xảy ra, vui lòng thử lại.'
}

// RT-10: nhắc lượt gọi chờ quá 3 phút — chỉ áp dụng cho yêu cầu còn "Chờ xử lý".
export const OVERDUE_MINUTES = 3

export function isRequestOverdue(item: StaffServiceRequest, nowMs: number): boolean {
  if (item.status !== 'pending') return false
  const createdMs = new Date(item.created_at.replace(' ', 'T')).getTime()
  if (Number.isNaN(createdMs)) return false
  return nowMs - createdMs >= OVERDUE_MINUTES * 60_000
}
