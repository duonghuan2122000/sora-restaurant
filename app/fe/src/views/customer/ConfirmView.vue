<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Button } from '@/components/ui/button'
import CustomerFooter from '@/components/customer/CustomerFooter.vue'
import { ApiError } from '@/lib/api'
import { lineTotal } from '@/lib/cartLine'
import { useSessionMenu } from '@/composables/useSessionMenu'
import { lineProblem, unitPrice } from '@/lib/itemDetail'
import { formatVnd } from '@/lib/format'
import { parseLineIssues, submitOrder, type LineIssue } from '@/lib/orders'
import { useCartStore } from '@/stores/cart'
import { useCustomerSessionStore } from '@/stores/customerSession'

const cart = useCartStore()
const session = useCustomerSessionStore()
const router = useRouter()

const updated = ref(false)
const { menu, items, error: menuError, reload } = useSessionMenu(() => {
  // Menu mới là nguồn giá: bỏ giá đã đồng ý và lỗi cũ (BR-02).
  seen.value = {}
  issues.value = {}
  updated.value = true
})
// Giá một phần gốc khách đã đồng ý (BR-02) theo khóa dòng; chưa có thì dùng giá trên menu.
const seen = ref<Record<string, number>>({})
const issues = ref<Record<string, LineIssue>>({})
const rows = computed(() =>
  cart.lines.map((l) => {
    const item = items.value.get(l.itemId)
    const base = seen.value[l.key] ?? item?.price ?? 0
    const price = item ? base + unitPrice(item, l.toppingIds) - item.price : 0
    const name = item?.name ?? (menu.value ? 'Món không còn trong menu' : 'Đang tải…')
    const problem = menu.value ? lineProblem(item, l) : null
    return { line: l, name, base, price, problem, total: lineTotal(price, [], l.qty) }
  }),
)
const blocked = computed(
  () =>
    rows.value.some((r) => r.problem) || Object.values(issues.value).some((i) => i.kind === 'blocked'),
)
function dropLine(key: string) {
  cart.remove(key)
  delete issues.value[key]
}

function acceptPrice(key: string) {
  const i = issues.value[key]
  if (i?.kind !== 'price_changed') return
  seen.value[key] = i.new
  delete issues.value[key]
}

const total = computed(() => rows.value.reduce((s, r) => s + r.total, 0))

// Khóa idempotency giữ nguyên khi thử lại cùng nội dung giỏ; đổi giỏ → khóa mới (BR-03).
let key = crypto.randomUUID()
let keyFor = JSON.stringify(cart.lines)
const sending = ref(false)
const error = ref<string | null>(null)

async function send() {
  if (sending.value || !cart.lines.length) return
  const token = session.current?.session.token
  if (!token) {
    error.value = 'Chưa có phiên bàn, vui lòng quét lại mã QR.'
    return
  }
  const snap = JSON.stringify(cart.lines)
  if (snap !== keyFor) {
    key = crypto.randomUUID()
    keyFor = snap
  }
  sending.value = true
  updated.value = false
  error.value = null
  issues.value = {}
  try {
    const prices = Object.fromEntries(rows.value.map((r) => [r.line.key, r.base]))
    await submitOrder(token, key, cart.lines, prices)
    cart.clear()
    await router.replace({ name: 'customer-home' })
  } catch (e) {
    if (e instanceof ApiError && e.status === 422) {
      issues.value = parseLineIssues(e.errors, cart.lines)
      if (Object.keys(issues.value).length) {
        error.value = 'Một số món cần bạn xem lại trước khi gửi.'
        // Phòng khi lỡ sự kiện realtime: lấy giá/trạng thái mới, giữ lỗi theo dòng để khách xác nhận.
        const kept = issues.value
        await reload()
        issues.value = kept
        return
      }
    }
    error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    sending.value = false
  }
}
</script>

<template>
  <section class="sora-confirm">
    <p v-if="!rows.length" class="sora-confirm__empty">
      Giỏ hàng đang trống.
      <RouterLink :to="{ name: 'customer-home' }">Về thực đơn</RouterLink>
    </p>
    <ul v-else class="sora-confirm__list">
      <li v-for="r in rows" :key="r.line.key" class="sora-confirm__row" data-test="confirm-row">
        <span>{{ r.line.qty }} × {{ r.name }}</span>
        <span>{{ formatVnd(r.total) }}</span>
        <small v-if="r.line.note" class="sora-confirm__note">{{ r.line.note }}</small>
        <div v-if="r.problem && !issues[r.line.key]" class="sora-confirm__issue" role="alert" data-test="problem">
          {{ r.problem }}
          <Button size="sm" variant="outline" data-test="drop" @click="dropLine(r.line.key)">Bỏ món</Button>
        </div>
        <div v-if="issues[r.line.key]" class="sora-confirm__issue" role="alert" data-test="issue">
          <template v-if="issues[r.line.key]!.kind === 'price_changed'">
            Giá mới {{ formatVnd((issues[r.line.key] as { new: number }).new) }}
            <Button size="sm" data-test="accept" @click="acceptPrice(r.line.key)">Đồng ý giá mới</Button>
          </template>
          <template v-else>{{ (issues[r.line.key] as { text: string }).text }}</template>
          <Button size="sm" variant="outline" data-test="drop" @click="dropLine(r.line.key)">Bỏ món</Button>
        </div>
      </li>
    </ul>
    <p v-if="updated && rows.length" class="sora-confirm__note" role="status" data-test="updated">
      Thực đơn vừa cập nhật, vui lòng kiểm tra lại giá trước khi gửi.
    </p>
    <p v-if="error || menuError" class="sora-confirm__error" role="alert" data-test="error">
      {{ error || menuError }}
    </p>

    <CustomerFooter>
      <div class="sora-confirm__footer">
        <span>
          Tổng <b data-test="sum">{{ formatVnd(total) }}</b>
        </span>
        <Button data-test="send" :disabled="sending || !menu || !rows.length || blocked" @click="send">
          {{ sending ? 'Đang gửi…' : 'Xác nhận gửi đơn' }}
        </Button>
      </div>
    </CustomerFooter>
  </section>
</template>

<style scoped lang="scss">
.sora-confirm {
  &__empty {
    padding: 48px 0;
    text-align: center;
    color: var(--muted-foreground);
    font-size: 14px;
  }

  &__list {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  &__row {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 4px 8px;
    padding: 10px 0;
    border-bottom: 1px solid var(--border);
  }

  &__note {
    flex-basis: 100%;
    color: var(--muted-foreground);
  }

  &__issue {
    flex-basis: 100%;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    color: var(--destructive);
    font-size: 13px;
  }

  &__error {
    margin-top: 12px;
    color: var(--destructive);
    font-size: 14px;
  }

  &__footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
  }
}
</style>
