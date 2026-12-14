<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { Button } from '@/components/ui/button'
import CategoryBar from '@/components/customer/CategoryBar.vue'
import CustomerFooter from '@/components/customer/CustomerFooter.vue'
import CallStaffSheet from '@/components/customer/CallStaffSheet.vue'
import ItemDetailSheet from '@/components/customer/ItemDetailSheet.vue'
import { useCartStore } from '@/stores/cart'
import type { LineSelection } from '@/lib/cartLine'
import MenuItemList from '@/components/customer/MenuItemList.vue'
import MenuHeader from '@/components/customer/MenuHeader.vue'
import {
  fakeCustomerMenu,
  fakeMenuHeader,
  type MenuItem,
  type MenuHeader as MenuHeaderData,
} from '@/lib/customerMenu'
import { matchesQuery } from '@/lib/searchText'
import { useCustomerSubtitle } from '@/layouts/useCustomerShell'
import { useCustomerSessionStore } from '@/stores/customerSession'

const session = useCustomerSessionStore()
const cart = useCartStore()
const picked = ref<MenuItem | null>(null)
const calling = ref(false)
function onAdd(sel: LineSelection, qty: number) {
  cart.add(sel, qty)
  picked.value = null
}
// Chi nhánh/bàn lấy từ phiên quét; phần còn lại là dữ liệu giả đến khi nối API menu (E-11).
const header = computed<MenuHeaderData>(() => ({
  ...fakeMenuHeader,
  ...(session.current && { branch: session.current.branch, table: session.current.table }),
}))
useCustomerSubtitle(() =>
  session.current ? `${session.current.branch.name} · Bàn ${session.current.table.name}` : '',
)

// Danh mục rỗng không hiện (dữ liệu giả đến khi nối API menu).
const query = ref('')
// Lọc theo tên món (bỏ dấu); danh mục không còn món khớp thì ẩn.
const categories = computed(() =>
  fakeCustomerMenu.categories
    .map((c) => ({ ...c, items: c.items.filter((i) => matchesQuery(i.name, query.value)) }))
    .filter((c) => c.items.length > 0),
)
const activeId = ref<number | null>(categories.value[0]?.id ?? null)
const sectionId = (id: number) => `sora-cat-${id}`

function goTo(id: number) {
  activeId.value = id
  document.getElementById(sectionId(id))?.scrollIntoView({ behavior: 'smooth', block: 'start' })
}

let observer: IntersectionObserver | undefined
onMounted(() => {
  if (typeof IntersectionObserver === 'undefined') return
  // Mục nào chạm vùng ngay dưới thanh dính thì là danh mục đang xem.
  observer = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (e.isIntersecting) activeId.value = Number(e.target.id.split('-')[2])
      }
    },
    { rootMargin: '-48px 0px -70% 0px' },
  )
  for (const c of categories.value) {
    const el = document.getElementById(sectionId(c.id))
    if (el) observer.observe(el)
  }
})
onBeforeUnmount(() => observer?.disconnect())
</script>

<template>
  <section class="sora-customer-home">
    <MenuHeader :header="header" />
    <input
      v-model="query"
      type="search"
      class="sora-customer-home__search"
      placeholder="Tìm món (vd. bun bo)"
      aria-label="Tìm món"
    />
    <CategoryBar :categories="categories" :model-value="activeId" @select="goTo" />
    <p v-if="!categories.length" class="sora-customer-home__empty">Không tìm thấy món phù hợp.</p>
    <section
      v-for="c in categories"
      :id="sectionId(c.id)"
      :key="c.id"
      class="sora-customer-home__cat"
    >
      <h2 class="sora-customer-home__title">{{ c.name }}</h2>
      <MenuItemList :items="c.items" :branch-open="header.open" @select="picked = $event" />
    </section>
    <ItemDetailSheet
      v-if="picked"
      :item="picked"
      @close="picked = null"
      @add="onAdd"
    />
    <CallStaffSheet
      v-if="calling && session.current"
      :token="session.current.session.token"
      @close="calling = false"
    />
    <CustomerFooter>
      <Button class="flex-1" variant="outline" :disabled="!session.current" @click="calling = true">Gọi nhân viên</Button>
      <Button class="flex-1" :disabled="!header.open">Xem giỏ</Button>
    </CustomerFooter>
  </section>
</template>

<style scoped lang="scss">
.sora-customer-home {
  &__cat {
    scroll-margin-top: 52px; // chừa chỗ cho thanh danh mục dính
  }

  &__search {
    width: 100%;
    margin-top: 10px;
    padding: 8px 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
  }

  &__empty {
    margin-top: 24px;
    text-align: center;
    color: var(--muted-foreground);
  }

  &__title {
    margin-top: 14px;
    font-size: 18px;
    font-weight: 600;
  }
}
</style>
