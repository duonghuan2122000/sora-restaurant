// Menu của phiên bàn (E-11) cho ba màn khách; hết món/đổi giá cập nhật ngay (RT-08, BR-01).
import { computed, onMounted, onUnmounted, ref, shallowRef } from 'vue'
import { useEcho } from '@/composables/useEcho'
import { useResyncOnReconnect } from '@/composables/useResyncOnReconnect'
import { ApiError } from '@/lib/api'
import { fetchSessionMenu, withWindows, type CustomerMenu } from '@/lib/customerMenu'
import { useCustomerSessionStore } from '@/stores/customerSession'

export function useSessionMenu(onUpdate?: () => void) {
  const session = useCustomerSessionStore()
  const token = session.current?.session.token
  const channel = session.current ? `branch.${session.current.branch.id}.menu` : ''
  const raw = shallowRef<CustomerMenu | null>(null)
  const now = ref(new Date())
  const error = ref<string | null>(token ? null : 'Chưa có phiên bàn, vui lòng quét lại mã QR.')
  const menu = computed(() => raw.value && withWindows(raw.value, now.value))
  const items = computed(
    () => new Map((menu.value?.categories ?? []).flatMap((c) => c.items).map((i) => [i.id, i])),
  )

  let latest = 0
  async function reload() {
    if (!token) return
    const seq = ++latest
    try {
      const next = await fetchSessionMenu(token)
      if (seq !== latest) return
      const updated = raw.value !== null
      raw.value = next
      error.value = null
      if (updated) onUpdate?.()
    } catch (e) {
      if (seq !== latest) return
      if (e instanceof ApiError && e.code === 'session_closed') session.close()
      // Đã có menu thì giữ menu cũ, lần sau đồng bộ lại.
      else if (!raw.value)
        error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
    }
  }

  // Kênh dùng chung giữa các trang khách: rời trang chỉ gỡ listener của mình, không rời kênh.
  const { echo } = useEcho()
  let timer: ReturnType<typeof setInterval> | undefined
  onMounted(() => {
    void reload()
    if (channel) echo.channel(channel).listen('.MenuChanged', reload)
    // Khung giờ bán đổi theo đồng hồ, không có sự kiện.
    timer = setInterval(() => (now.value = new Date()), 60_000)
  })
  onUnmounted(() => {
    latest++
    clearInterval(timer)
    if (channel) echo.channel(channel).stopListening('.MenuChanged', reload)
  })
  useResyncOnReconnect(() => void reload())

  return { menu, items, error, reload }
}
