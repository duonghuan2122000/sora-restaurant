<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { ApiError } from '@/lib/api'
import { formatVnd } from '@/lib/format'
import { fetchSessionOrders, itemStatusLabel, type SessionOrders } from '@/lib/orders'
import { useCustomerSessionStore } from '@/stores/customerSession'

const session = useCustomerSessionStore()
const data = ref<SessionOrders | null>(null)
const error = ref<string | null>(null)
const closed = ref(false)

onMounted(async () => {
  const token = session.current?.session.token
  if (!token) {
    error.value = 'Chưa có phiên bàn, vui lòng quét lại mã QR.'
    return
  }
  try {
    data.value = await fetchSessionOrders(token)
    closed.value = data.value.session.status === 'closed'
  } catch (e) {
    if (e instanceof ApiError && e.code === 'session_closed') {
      closed.value = true
      return
    }
    error.value = 'Không tải được đơn của bàn, vui lòng thử lại.'
  }
})
</script>

<template>
  <section class="sora-orders">
    <div v-if="closed" data-test="thanks">
      <h2>Cảm ơn quý khách!</h2>
      <p>Bàn đã được đóng. Hẹn gặp lại quý khách. Nếu muốn gọi thêm, vui lòng quét lại mã QR tại bàn.</p>
    </div>
    <p v-else-if="error" role="alert" data-test="error">{{ error }}</p>
    <p v-else-if="data && !data.batches.length" data-test="empty">Bàn chưa gọi món nào.</p>
    <template v-else-if="data">
      <article v-for="b in data.batches" :key="b.id" data-test="batch">
        <ul>
          <li v-for="i in b.items" :key="i.id" data-test="item" :class="{ 'is-cancelled': i.status === 'cancelled' }">
            <span>{{ i.qty }} × {{ i.name }}</span>
            <span data-test="status">{{ itemStatusLabel(i.status) }}</span>
            <small v-if="i.cancel_reason">{{ i.cancel_reason }}</small>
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
    justify-content: space-between;
    gap: 4px 8px;
    padding: 8px 0;
  }
  .is-cancelled {
    text-decoration: line-through;
    color: var(--muted-foreground);
  }
}
</style>
