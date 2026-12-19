<script setup lang="ts">
import { computed, ref } from 'vue'
import { RouterView, useRoute } from 'vue-router'
import { UtensilsCrossed } from 'lucide-vue-next'
import ThemeToggle from '@/components/ThemeToggle.vue'
import SessionChannel from '@/components/customer/SessionChannel.vue'
import { useCustomerSessionStore } from '@/stores/customerSession'
import { CUSTOMER_FOOTER_ID, useCustomerShell } from './useCustomerShell'

const { subtitle, hasFooter } = useCustomerShell()

// RT-07: nghe kênh phiên ở khung chung để mọi trang khách đều được báo đóng bàn/chuyển bàn.
const session = useCustomerSessionStore()
const route = useRoute()
const movedTo = ref<string | null>(null)
// Quét QR mới và thực đơn chi nhánh (chỉ xem) không phụ thuộc phiên cũ.
const closed = computed(
  () =>
    session.current?.session.status === 'closed' &&
    route.name !== 'customer-scan' &&
    route.name !== 'customer-branch-menu',
)
</script>

<template>
  <div class="sora-customer">
    <div class="sora-customer__phone">
      <header class="sora-customer__header">
        <span class="sora-customer__logo" aria-hidden="true"><UtensilsCrossed :size="16" /></span>
        <div class="sora-customer__brand">
          <b class="sora-customer__name">Sora Restaurant</b>
          <small v-if="subtitle" class="sora-customer__sub">{{ subtitle }}</small>
        </div>
        <ThemeToggle compact />
      </header>
      <main class="sora-customer__body">
        <SessionChannel
          v-if="session.current"
          :key="session.current.session.token"
          :token="session.current.session.token"
          @moved="movedTo = $event"
        />
        <div v-if="closed" class="sora-customer__closed" data-test="session-closed">
          <h2>Cảm ơn quý khách!</h2>
          <p>Bàn đã được đóng. Hẹn gặp lại quý khách. Nếu muốn gọi thêm, vui lòng quét lại mã QR tại bàn.</p>
        </div>
        <template v-else>
          <p v-if="movedTo" role="status" class="sora-customer__moved" data-test="session-moved">
            Bàn của bạn đã được chuyển sang {{ movedTo }}.
            <button type="button" aria-label="Đóng thông báo" @click="movedTo = null">✕</button>
          </p>
          <RouterView />
        </template>
      </main>
      <footer
        :id="CUSTOMER_FOOTER_ID"
        class="sora-customer__footer"
        :class="{ 'sora-customer__footer--hidden': !hasFooter }"
      />
    </div>
  </div>
</template>

<style scoped lang="scss">
.sora-customer {
  min-height: 100svh;
  background: var(--background);
  color: var(--foreground);

  &__phone {
    display: flex;
    flex-direction: column;
    height: 100svh;
    background: var(--card);
    overflow: hidden;
  }

  &__header {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: none;
    padding: 12px 16px 10px;
    border-bottom: 1px solid var(--border);
  }

  &__logo {
    display: grid;
    place-items: center;
    flex: none;
    width: 28px;
    height: 28px;
    border-radius: 8px;
    background: var(--primary);
    color: var(--primary-foreground);
  }

  &__brand {
    flex: 1;
    min-width: 0;
  }

  &__name {
    display: block;
    font-size: 16px;
    font-weight: 600;
    line-height: 1.25;
  }

  &__sub {
    display: block;
    overflow: hidden;
    color: var(--muted-foreground);
    font-size: 12px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  &__body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 0 14px 14px;
  }

  &__closed {
    padding: 48px 0;
    text-align: center;
  }

  &__moved {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin-top: 10px;
    padding: 8px 12px;
    border-radius: 8px;
    background: var(--muted);
    font-size: 14px;
  }

  &__footer {
    flex: none;
    display: flex;
    gap: 8px;
    padding: 10px 14px calc(10px + env(safe-area-inset-bottom, 0px));
    border-top: 1px solid var(--border);
    background: var(--card);

    &--hidden {
      display: none;
    }
  }
}

@media (min-width: 768px) {
  .sora-customer {
    display: grid;
    place-items: center;
    padding: 24px 16px;
    background: var(--muted);

    &__phone {
      width: 100%;
      max-width: 420px;
      height: min(760px, calc(100svh - 48px));
      border: 1px solid var(--border);
      border-radius: 28px;
      box-shadow: 0 12px 32px rgb(0 0 0 / 8%);
    }
  }
}
</style>
