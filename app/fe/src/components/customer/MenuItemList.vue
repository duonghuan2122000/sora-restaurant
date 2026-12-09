<script setup lang="ts">
import MenuItemCard from '@/components/customer/MenuItemCard.vue'
import type { MenuItem } from '@/lib/customerMenu'

defineProps<{ items: MenuItem[] }>()
defineEmits<{ select: [item: MenuItem] }>()
</script>

<template>
  <ul class="sora-menu-list">
    <li v-for="i in items" :key="i.id" class="sora-menu-list__row">
      <MenuItemCard :item="i" @select="$emit('select', $event)" />
    </li>
  </ul>
</template>

<style scoped lang="scss">
.sora-menu-list {
  margin-top: 8px;
  list-style: none;
  padding: 0;

  &__row {
    border-bottom: 1px solid var(--border);
  }
}
</style>
