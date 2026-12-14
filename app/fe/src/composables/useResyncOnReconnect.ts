// Đồng bộ lại (RT-12): sau khi nối lại realtime, màn gọi hàm tải lại danh sách của mình (BR-12).
import { watch } from 'vue'
import { useEchoState } from '@/composables/useEcho'

/** Gọi trong setup(); `reload` chạy mỗi lần về `connected` sau khi đã `offline` (không chạy ở lần kết nối đầu). */
export function useResyncOnReconnect(reload: () => void) {
  let wasOffline = false
  watch(useEchoState(), (s) => {
    if (s === 'offline') wasOffline = true
    else if (s === 'connected' && wasOffline) {
      wasOffline = false
      reload()
    }
  })
}
