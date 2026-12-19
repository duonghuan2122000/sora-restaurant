<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import ConnectionBanner from '@/components/ConnectionBanner.vue'
import { Button } from '@/components/ui/button'
import { useEcho } from '@/composables/useEcho'
import { useResyncOnReconnect } from '@/composables/useResyncOnReconnect'
import { ApiError } from '@/lib/api'
import { formatVnd } from '@/lib/format'
import {
  applyItemStatus,
  cancelOrderItem,
  fetchSessionOrders,
  itemStatusLabel,
  type ItemStatusEvent,
  type SessionOrders,
} from '@/lib/orders'
import { useCustomerSessionStore } from '@/stores/customerSession'

const session = useCustomerSessionStore()
const data = ref<SessionOrders | null>(null)
const error = ref<string | null>(null)
const closed = ref(false)
const cancelling = ref<number | null>(null)
const actionError = ref<string | null>(null)
const notice = ref<string | null>(null)

// RT-06: nghe trạng thái món realtime của phiên hiện tại trên kênh công khai `session.{token}`.
const channelToken = session.current?.session.token
const { echo } = useEcho()
if (channelToken) {
  echo.channel(`session.${channelToken}`).listen('.OrderItemStatusChanged', (e: ItemStatusEvent) => {
    if (data.value && !closed.value) applyItemStatus(data.value, e)
  })
}
onUnmounted(() => {
  // Chỉ gỡ listener của trang này: kênh còn được khung khách nghe (RT-07).
  if (channelToken) echo.channel(`session.${channelToken}`).stopListening('.OrderItemStatusChanged')
})

async function load() {
  const token = session.current?.session.token
  if (!token) {
    error.value = 'Chưa có phiên bàn, vui lòng quét lại mã QR.'
    return
  }
  try {
    data.value = await fetchSessionOrders(token)
    closed.value = data.value.session.status === 'closed'
    error.value = null
  } catch (e) {
    if (e instanceof ApiError && e.code === 'session_closed') {
      closed.value = true
      return
    }
    error.value = 'Không tải được đơn của bàn, vui lòng thử lại.'
  }
}

async function cancelItem(id: number) {
  const token = session.current?.session.token
  if (!token || cancelling.value !== null) return
  cancelling.value = id
  actionError.value = null
  notice.value = null
  try {
    await cancelOrderItem(token, id)
    notice.value = 'Đã hủy món.'
  } catch (e) {
    if (e instanceof ApiError && e.code === 'session_closed') {
      closed.value = true
      return
    }
    actionError.value = e instanceof ApiError ? e.message : 'Không hủy được món, vui lòng thử lại.'
  } finally {
    cancelling.value = null
  }
  // Tải lại để phản ánh trạng thái thật (kể cả khi bị từ chối vì món vừa được xác nhận).
  await load()
}

onMounted(load)
// BR-12: nối lại sau khi mất mạng thì tải lại đơn để bù sự kiện đã lỡ.
useResyncOnReconnect(load)
</script>

<template>
  <section class="sora-orders">
    <ConnectionBanner />
    <div v-if="closed" data-test="thanks">
      <h2>Cảm ơn quý khách!</h2>
      <p>Bàn đã được đóng. Hẹn gặp lại quý khách. Nếu muốn gọi thêm, vui lòng quét lại mã QR tại bàn.</p>
    </div>
    <p v-else-if="error" role="alert" data-test="error">{{ error }}</p>
    <p v-else-if="data && !data.batches.length" data-test="empty">Bàn chưa gọi món nào.</p>
    <template v-else-if="data">
      <p v-if="actionError" role="alert" class="sora-orders__error" data-test="action-error">{{ actionError }}</p>
      <p v-if="notice" role="status" class="sora-orders__notice" data-test="notice">{{ notice }}</p>
      <article v-for="b in data.batches" :key="b.id" data-test="batch">
        <ul>
          <li v-for="i in b.items" :key="i.id" data-test="item" :class="{ 'is-cancelled': i.status === 'cancelled' }">
            <span>{{ i.qty }} × {{ i.name }}</span>
            <span data-test="status">{{ itemStatusLabel(i.status) }}</span>
            <small v-if="i.cancel_reason">{{ i.cancel_reason }}</small>
            <Button
              v-if="i.status === 'pending'"
              size="sm"
              variant="outline"
              data-test="cancel"
              :disabled="cancelling !== null"
              @click="cancelItem(i.id)"
            >
              {{ cancelling === i.id ? 'Đang hủy…' : 'Hủy' }}
            </Button>
          </li>
        </ul>
      </article>
      <p>
        Tổng tham khảo (không tính món hủy): <b data-test="total">{{ formatVnd(data.total) }}</b>
      </p>
    </template>
  </section>
</template>

<style scoped lang="scss">
.sora-orders {
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 4px 8px;
    padding: 8px 0;
  }
  .is-cancelled {
    text-decoration: line-through;
    color: var(--muted-foreground);
  }
  &__error {
    color: var(--destructive);
  }
  &__notice {
    color: var(--muted-foreground);
  }
}
</style>
