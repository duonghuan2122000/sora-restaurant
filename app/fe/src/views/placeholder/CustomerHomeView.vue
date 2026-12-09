<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { Button } from '@/components/ui/button'
import CategoryBar from '@/components/customer/CategoryBar.vue'
import CustomerFooter from '@/components/customer/CustomerFooter.vue'
import MenuHeader from '@/components/customer/MenuHeader.vue'
import {
  fakeCustomerMenu,
  fakeMenuHeader,
  type MenuHeader as MenuHeaderData,
} from '@/lib/customerMenu'
import { useCustomerSubtitle } from '@/layouts/useCustomerShell'
import { useCustomerSessionStore } from '@/stores/customerSession'

const session = useCustomerSessionStore()
// Chi nhánh/bàn lấy từ phiên quét; phần còn lại là dữ liệu giả đến khi nối API menu (E-11).
const header = computed<MenuHeaderData>(() => ({
  ...fakeMenuHeader,
  ...(session.current && { branch: session.current.branch, table: session.current.table }),
}))
useCustomerSubtitle(() =>
  session.current ? `${session.current.branch.name} · Bàn ${session.current.table.name}` : '',
)

// Danh mục rỗng không hiện (dữ liệu giả đến khi nối API menu).
const categories = fakeCustomerMenu.categories.filter((c) => c.items.length > 0)
const activeId = ref<number | null>(categories[0]?.id ?? null)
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
  for (const c of categories) {
    const el = document.getElementById(sectionId(c.id))
    if (el) observer.observe(el)
  }
})
onBeforeUnmount(() => observer?.disconnect())
</script>

<template>
  <section class="sora-customer-home">
    <MenuHeader :header="header" />
    <CategoryBar :categories="categories" :model-value="activeId" @select="goTo" />
    <section
      v-for="c in categories"
      :id="sectionId(c.id)"
      :key="c.id"
      class="sora-customer-home__cat"
    >
      <h2 class="sora-customer-home__title">{{ c.name }}</h2>
      <ul class="sora-customer-home__list">
        <li v-for="i in c.items" :key="i.id" class="sora-customer-home__row">{{ i.name }}</li>
      </ul>
    </section>
    <CustomerFooter>
      <Button class="flex-1" variant="outline">Gọi nhân viên</Button>
      <Button class="flex-1">Xem giỏ</Button>
    </CustomerFooter>
  </section>
</template>

<style scoped lang="scss">
.sora-customer-home {
  &__cat {
    scroll-margin-top: 52px; // chừa chỗ cho thanh danh mục dính
  }

  &__title {
    margin-top: 14px;
    font-size: 18px;
    font-weight: 600;
  }

  &__list {
    margin-top: 8px;
    list-style: none;
    padding: 0;
  }

  &__row {
    padding: 14px 0;
    border-bottom: 1px solid var(--border);
  }
}
</style>
