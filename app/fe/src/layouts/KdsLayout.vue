<script setup lang="ts">
import { RouterView } from 'vue-router'
import BranchSwitcher from '@/components/BranchSwitcher.vue'

// Gốc layout luôn có class `dark` để ép giao diện tối cục bộ, bất kể chế độ của người dùng.
</script>

<template>
  <div class="sora-kds-layout dark">
    <header class="sora-kds-layout__header">
      <h1 class="sora-kds-layout__title">Bếp</h1>
      <div class="sora-kds-layout__actions">
        <BranchSwitcher />
        <slot name="actions" />
      </div>
    </header>
    <main class="sora-kds-layout__content">
      <slot>
        <RouterView />
      </slot>
    </main>
  </div>
</template>

<style scoped lang="scss">
.sora-kds-layout {
  display: flex;
  flex-direction: column;
  min-height: 100svh;
  background-color: var(--background);
  color: var(--foreground);
  font-size: 1.25rem; // chữ lớn, đọc được từ xa
  line-height: 1.5;

  &__header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.75rem 1.5rem;
    border-bottom: 1px solid var(--border);
  }

  &__title {
    font-size: 1.75rem;
    font-weight: 700;
  }

  &__actions {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  &__content {
    flex: 1;
    padding: 1.5rem;
  }
}
</style>
