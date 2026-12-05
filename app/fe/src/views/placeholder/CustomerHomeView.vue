<script setup lang="ts">
import { Button } from '@/components/ui/button'
import CustomerFooter from '@/components/customer/CustomerFooter.vue'
import { useCustomerSubtitle } from '@/layouts/useCustomerShell'

// Dữ liệu mẫu: chi nhánh/bàn thật sẽ lấy từ phiên khách (F-03).
useCustomerSubtitle('Chi nhánh Quận 1 · Bàn 12 · 10:00–22:00')
const rows = Array.from({ length: 20 }, (_, i) => `Món mẫu ${i + 1}`)
</script>

<template>
  <section class="sora-customer-home">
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
