<script setup lang="ts">
import { computed } from 'vue'
import { Minus, Plus, Trash2 } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import CustomerFooter from '@/components/customer/CustomerFooter.vue'
import { fakeCustomerMenu } from '@/lib/customerMenu'
import { lineTotal } from '@/lib/cartLine'
import { formatVnd } from '@/lib/format'
import { useCartStore } from '@/stores/cart'

const cart = useCartStore()

// shortcut: giá = giá món (menu giả chưa có biến thể/topping), nối giá thật khi E-11 có biến thể.
const items = new Map(fakeCustomerMenu.categories.flatMap((c) => c.items).map((i) => [i.id, i]))

const rows = computed(() =>
  cart.lines.map((l) => {
    const item = items.get(l.itemId)
    const price = item?.price ?? 0
    return { line: l, name: item?.name ?? 'Món không còn trong menu', price, total: lineTotal(price, [], l.qty) }
  }),
)
const total = computed(() => rows.value.reduce((s, r) => s + r.total, 0))

function onNote(key: string, e: Event) {
  cart.setNote(key, (e.target as HTMLInputElement).value)
}
</script>

<template>
  <section class="sora-cart">
    <div v-if="!rows.length" class="sora-cart__empty">
      <p>Giỏ hàng đang trống.</p>
      <Button as-child variant="outline"><RouterLink :to="{ name: 'customer-home' }">Về thực đơn</RouterLink></Button>
    </div>
    <ul v-else class="sora-cart__list">
      <li v-for="r in rows" :key="r.line.key" class="sora-cart__row" data-test="cart-row">
        <div class="sora-cart__head">
          <b class="sora-cart__name">{{ r.name }}</b>
          <span class="sora-cart__total">{{ formatVnd(r.total) }}</span>
        </div>
        <small class="sora-cart__price">{{ formatVnd(r.price) }}</small>
        <input
          class="sora-cart__note"
          type="text"
          maxlength="200"
          placeholder="Ghi chú (ít cay, không hành…)"
          :value="r.line.note"
          @change="onNote(r.line.key, $event)"
        />
        <div class="sora-cart__actions">
          <Button size="icon" variant="outline" aria-label="Giảm" @click="cart.setQty(r.line.key, r.line.qty - 1)">
            <Minus :size="14" />
          </Button>
          <span class="sora-cart__qty" data-test="qty">{{ r.line.qty }}</span>
          <Button size="icon" variant="outline" aria-label="Tăng" @click="cart.setQty(r.line.key, r.line.qty + 1)">
            <Plus :size="14" />
          </Button>
          <Button size="icon" variant="ghost" aria-label="Xóa" @click="cart.remove(r.line.key)">
            <Trash2 :size="14" />
          </Button>
        </div>
      </li>
    </ul>

    <CustomerFooter>
      <div class="sora-cart__footer">
        <span>
          Tổng <b data-test="sum">{{ formatVnd(total) }}</b>
        </span>
        <Button v-if="rows.length" as-child>
          <RouterLink :to="{ name: 'customer-confirm' }">Gửi đơn</RouterLink>
        </Button>
        <Button v-else disabled>Gửi đơn</Button>
      </div>
    </CustomerFooter>
  </section>
</template>

<style scoped lang="scss">
.sora-cart {
  &__empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 48px 0;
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
    flex-direction: column;
    gap: 6px;
    padding: 12px 0;
    border-bottom: 1px solid var(--border);
  }

  &__head {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }

  &__price {
    color: var(--muted-foreground);
  }

  &__note {
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 6px 8px;
    font-size: 13px;
    background: transparent;
  }

  &__actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  &__qty {
    min-width: 24px;
    text-align: center;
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
