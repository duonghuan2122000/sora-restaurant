<script setup lang="ts">
// RT-07: nghe đóng bàn/chuyển bàn trên kênh công khai `session.{token}`; không hiển thị gì.
import { onMounted, onUnmounted } from 'vue'
import { useEcho } from '@/composables/useEcho'
import { useResyncOnReconnect } from '@/composables/useResyncOnReconnect'
import { ApiError } from '@/lib/api'
import { fetchSessionOrders, type SessionMovedEvent } from '@/lib/orders'
import { useCustomerSessionStore } from '@/stores/customerSession'

const props = defineProps<{ token: string }>()
const emit = defineEmits<{ moved: [tableName: string] }>()
const session = useCustomerSessionStore()

function move(id: number, name: string) {
  session.moveTo({ id, name })
  emit('moved', name)
}

const { echo } = useEcho()
const name = `session.${props.token}`
echo
  .channel(name)
  .listen('.TableSessionClosed', () => session.close())
  .listen('.TableSessionMoved', (e: SessionMovedEvent) => {
    // Khách ngồi ở bàn đã gộp vào phiên không bị chuyển theo bàn chính.
    if (session.current?.table.id === e.from_table_id) move(e.table_id, e.table_name)
  })
onUnmounted(() => echo.leaveChannel(name))

/** Bù sự kiện lỡ khi tải lại trang hoặc mất mạng (BR-12). */
async function sync() {
  try {
    const { session: s } = await fetchSessionOrders(props.token)
    if (props.token !== session.current?.session.token) return
    if (s.status === 'closed') return session.close()
    const here = session.current.table.id
    if (s.table_id && s.table_name && s.table_id !== here && !s.merged_table_ids?.includes(here))
      move(s.table_id, s.table_name)
  } catch (e) {
    if (e instanceof ApiError && e.code === 'session_closed') session.close()
    // Lỗi khác (mất mạng…): giữ nguyên, lần nối lại sau sẽ đồng bộ.
  }
}

onMounted(sync)
useResyncOnReconnect(sync)
</script>

<template>
  <span hidden />
</template>
