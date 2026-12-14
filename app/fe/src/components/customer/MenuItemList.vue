<script setup lang="ts">
import MenuItemCard from '@/components/customer/MenuItemCard.vue'
import type { MenuItem } from '@/lib/customerMenu'

withDefaults(defineProps<{ items: MenuItem[]; branchOpen?: boolean }>(), { branchOpen: true })
defineEmits<{ select: [item: MenuItem] }>()
</script>

<template>
  <ul class="sora-menu-list">
    <li v-for="i in items" :key="i.id" class="sora-menu-list__row">
      <MenuItemCard :item="i" :branch-open="branchOpen" @select="$emit('select', $event)" />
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
