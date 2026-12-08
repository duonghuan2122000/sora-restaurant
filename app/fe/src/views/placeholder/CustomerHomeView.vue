<script setup lang="ts">
import { computed } from 'vue'
import { Button } from '@/components/ui/button'
import CustomerFooter from '@/components/customer/CustomerFooter.vue'
import MenuHeader from '@/components/customer/MenuHeader.vue'
import { fakeMenuHeader, type MenuHeader as MenuHeaderData } from '@/lib/customerMenu'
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
const rows = Array.from({ length: 20 }, (_, i) => `Món mẫu ${i + 1}`)
</script>

<template>
  <section class="sora-customer-home">
    <MenuHeader :header="header" />
    <h1 class="sora-customer-home__title">Khách (/m)</h1>
    <p class="sora-customer-home__hint">Trang tạm trong khung khách (N-16).</p>
    <ul class="sora-customer-home__list">
      <li v-for="r in rows" :key="r" class="sora-customer-home__row">{{ r }}</li>
    </ul>
    <CustomerFooter>
      <Button class="flex-1" variant="outline">Gọi nhân viên</Button>
      <Button class="flex-1">Xem giỏ</Button>
    </CustomerFooter>
  </section>
</template>

<style scoped lang="scss">
.sora-customer-home {
  &__title {
    margin-top: 14px;
    font-size: 18px;
    font-weight: 600;
  }

  &__hint {
    color: var(--muted-foreground);
    font-size: 13px;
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
