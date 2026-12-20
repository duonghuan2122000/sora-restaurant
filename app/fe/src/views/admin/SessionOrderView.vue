<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { Minus, Plus, Trash2 } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import CategoryBar from '@/components/customer/CategoryBar.vue'
import MenuItemList from '@/components/customer/MenuItemList.vue'
import ItemDetailSheet from '@/components/customer/ItemDetailSheet.vue'
import { ApiError } from '@/lib/api'
import { lineTotal, type LineSelection } from '@/lib/cartLine'
import { fetchBranchMenu, type BranchMenu, type MenuItem } from '@/lib/customerMenu'
import { formatVnd } from '@/lib/format'
import { unitPrice } from '@/lib/itemDetail'
import { parseLineIssues, type LineIssue } from '@/lib/orders'
import { matchesQuery } from '@/lib/searchText'
import { submitStaffOrder } from '@/lib/tableOrders'
import { useAuthStore } from '@/stores/auth'
import { useCartStore } from '@/stores/cart'

const auth = useAuthStore()
const cart = useCartStore()
const route = useRoute()

const sessionId = computed(() => Number(route.params.id))
const branch = computed(() => auth.currentBranch)

const menu = ref<BranchMenu | null>(null)
const loading = ref(true)
const loadError = ref('')
const query = ref('')
const activeId = ref<number | null>(null)
const picked = ref<MenuItem | null>(null)

const categories = computed(() =>
  (menu.value?.categories ?? [])
    .map((c) => ({ ...c, items: c.items.filter((i) => matchesQuery(i.name, query.value)) }))
    .filter((c) => c.items.length > 0),
)

const items = computed(
  () => new Map((menu.value?.categories ?? []).flatMap((c) => c.items).map((i) => [i.id, i])),
)

const sectionId = (id: number) => `sora-session-order-cat-${id}`
function goTo(id: number) {
  activeId.value = id
  document.getElementById(sectionId(id))?.scrollIntoView({ behavior: 'smooth', block: 'start' })
}

async function load() {
  const b = branch.value
  if (!b) {
    loading.value = false
    return
  }
  loading.value = true
  loadError.value = ''
  try {
    menu.value = await fetchBranchMenu(b.code)
    activeId.value = menu.value.categories[0]?.id ?? null
  } catch (e) {
    menu.value = null
    loadError.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    loading.value = false
  }
}

onMounted(load)

function onAdd(sel: LineSelection, qty: number) {
  cart.add(sel, qty)
  picked.value = null
}

const seen = ref<Record<string, number>>({})
const issues = ref<Record<string, LineIssue>>({})
const blocked = computed(() => Object.values(issues.value).some((i) => i.kind === 'blocked'))

const rows = computed(() =>
  cart.lines.map((l) => {
    const item = items.value.get(l.itemId)
    const base = seen.value[l.key] ?? item?.price ?? 0
    const price = item ? base + unitPrice(item, l.toppingIds) - item.price : base
    return { line: l, name: item?.name ?? 'Món không còn trong menu', price, total: lineTotal(price, [], l.qty) }
  }),
)
const total = computed(() => rows.value.reduce((s, r) => s + r.total, 0))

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

function onNote(key: string, e: Event) {
  cart.setNote(key, (e.target as HTMLInputElement).value)
}

// Khóa idempotency giữ nguyên khi thử lại cùng nội dung giỏ; đổi giỏ → khóa mới (BR-03).
let key = crypto.randomUUID()
let keyFor = JSON.stringify(cart.lines)
const sending = ref(false)
const error = ref<string | null>(null)
const sent = ref(false)

async function send() {
  if (sending.value || !cart.lines.length) return
  const b = branch.value
  if (!b) {
    error.value = 'Chưa chọn chi nhánh làm việc.'
    return
  }
  const snap = JSON.stringify(cart.lines)
  if (snap !== keyFor) {
    key = crypto.randomUUID()
    keyFor = snap
  }
  sending.value = true
  error.value = null
  sent.value = false
  issues.value = {}
  try {
    await submitStaffOrder(b.id, sessionId.value, key, cart.lines, seen.value)
    cart.clear()
    seen.value = {}
    sent.value = true
  } catch (e) {
    if (e instanceof ApiError && e.status === 422) {
      issues.value = parseLineIssues(e.errors, cart.lines)
      if (Object.keys(issues.value).length) {
        error.value = 'Một số món cần xem lại trước khi gửi.'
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
  <section class="sora-session-order">
    <div class="sora-session-order__head">
      <h1>Thêm món hộ khách</h1>
      <RouterLink :to="{ name: 'admin-table-map' }">Về sơ đồ bàn</RouterLink>
    </div>

    <p v-if="!branch" data-testid="no-branch">Hãy chọn chi nhánh ở thanh trên.</p>
    <template v-else>
      <p v-if="loading" role="status">Đang tải thực đơn…</p>
      <div v-else-if="loadError" role="alert">
        <p>{{ loadError }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <template v-else-if="menu">
        <input
          v-model="query"
          type="search"
          class="sora-session-order__search"
          placeholder="Tìm món (vd. bun bo)"
          aria-label="Tìm món"
        />
        <CategoryBar :categories="categories" :model-value="activeId" @select="goTo" />
        <p v-if="!categories.length" class="sora-session-order__empty">Không tìm thấy món phù hợp.</p>
        <section
          v-for="c in categories"
          :id="sectionId(c.id)"
          :key="c.id"
          class="sora-session-order__cat"
        >
          <h2 class="sora-session-order__title">{{ c.name }}</h2>
          <MenuItemList :items="c.items" @select="picked = $event" />
        </section>
      </template>

      <section class="sora-session-order__cart" aria-label="Giỏ món hộ khách">
        <h2 class="sora-session-order__title">Món đã chọn</h2>
        <p v-if="!rows.length" class="sora-session-order__empty">Chưa có món nào trong giỏ.</p>
        <ul v-else class="sora-session-order__list">
          <li v-for="r in rows" :key="r.line.key" class="sora-session-order__row" data-test="order-row">
            <div class="sora-session-order__row-head">
              <b>{{ r.name }}</b>
              <span>{{ formatVnd(r.total) }}</span>
            </div>
            <input
              class="sora-session-order__note"
              type="text"
              maxlength="200"
              placeholder="Ghi chú (ít cay, không hành…)"
              :value="r.line.note"
              @change="onNote(r.line.key, $event)"
            />
            <div class="sora-session-order__actions">
              <Button size="sm" variant="outline" aria-label="Giảm" @click="cart.setQty(r.line.key, r.line.qty - 1)">
                <Minus :size="14" />
              </Button>
              <span data-test="qty">{{ r.line.qty }}</span>
              <Button size="sm" variant="outline" aria-label="Tăng" @click="cart.setQty(r.line.key, r.line.qty + 1)">
                <Plus :size="14" />
              </Button>
              <Button size="sm" variant="ghost" aria-label="Xóa" @click="cart.remove(r.line.key)">
                <Trash2 :size="14" />
              </Button>
            </div>
            <div v-if="issues[r.line.key]" class="sora-session-order__issue" role="alert" data-test="issue">
              <template v-if="issues[r.line.key]!.kind === 'price_changed'">
                Giá mới {{ formatVnd((issues[r.line.key] as { new: number }).new) }}
                <Button size="sm" data-test="accept" @click="acceptPrice(r.line.key)">Đồng ý giá mới</Button>
              </template>
              <template v-else>{{ (issues[r.line.key] as { text: string }).text }}</template>
              <Button size="sm" variant="outline" data-test="drop" @click="dropLine(r.line.key)">Bỏ món</Button>
            </div>
          </li>
        </ul>
        <p v-if="error" class="sora-session-order__error" role="alert" data-test="error">{{ error }}</p>
        <p v-if="sent" class="sora-session-order__sent" role="status" data-test="sent">
          Đã gửi món hộ khách. Lượt gọi đã vào danh sách chờ xác nhận.
        </p>
        <div class="sora-session-order__footer">
          <span>Tổng <b data-test="sum">{{ formatVnd(total) }}</b></span>
          <Button
            :disabled="sending || !rows.length || blocked"
            data-test="send"
            @click="send"
          >
            {{ sending ? 'Đang gửi…' : 'Gửi món' }}
          </Button>
        </div>
      </section>

      <ItemDetailSheet v-if="picked" :item="picked" @close="picked = null" @add="onAdd" />
    </template>
  </section>
</template>

<style scoped lang="scss">
.sora-session-order {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;

    h1 {
      font-size: 1.25rem;
      font-weight: 600;
    }

    a {
      color: var(--primary);
      font-size: 0.875rem;
    }
  }

  &__search {
    width: 100%;
    padding: 8px 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
  }

  &__cat {
    scroll-margin-top: 52px;
  }

  &__title {
    margin-top: 0.75rem;
    font-size: 1.125rem;
    font-weight: 600;
  }

  &__empty {
    margin-top: 0.75rem;
    color: var(--muted-foreground);
    font-size: 0.875rem;
  }

  &__cart {
    padding-top: 0.75rem;
    border-top: 1px solid var(--border);
  }

  &__list {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  &__row {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 0;
    border-bottom: 1px solid var(--border);
  }

  &__row-head {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }

  &__note {
    padding: 6px 8px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
    font-size: 0.8125rem;
  }

  &__actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  &__issue {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    color: var(--destructive);
    font-size: 0.8125rem;
  }

  &__error {
    margin-top: 0.5rem;
    color: var(--destructive);
    font-size: 0.875rem;
  }

  &__sent {
    margin-top: 0.5rem;
    color: #14532d;
    font-size: 0.875rem;
  }

  &__footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-top: 0.75rem;
  }
}
</style>
