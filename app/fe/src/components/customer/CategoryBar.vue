<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import type { MenuCategory } from '@/lib/customerMenu'

const props = defineProps<{ categories: MenuCategory[]; modelValue: number | null }>()
const emit = defineEmits<{ select: [id: number] }>()

const bar = ref<HTMLElement | null>(null)

// Giữ nút đang chọn trong tầm nhìn khi thanh cuộn ngang.
watch(
  () => props.modelValue,
  async () => {
    await nextTick()
    bar.value?.querySelector('[aria-current=true]')?.scrollIntoView?.({
      inline: 'center',
      block: 'nearest',
    })
  },
)
</script>

<template>
  <nav ref="bar" class="sora-category-bar" aria-label="Danh mục">
    <button
      v-for="c in categories"
      :key="c.id"
      type="button"
      class="sora-category-bar__item"
      :class="{ 'sora-category-bar__item--active': c.id === modelValue }"
      :aria-current="c.id === modelValue"
      @click="emit('select', c.id)"
    >
      {{ c.name }}
    </button>
  </nav>
</template>

<style scoped lang="scss">
.sora-category-bar {
  position: sticky;
  top: 0;
  z-index: 10;
  display: flex;
  gap: 8px;
  margin: 0 -14px;
  padding: 8px 14px;
  overflow-x: auto;
  background: var(--card);
  border-bottom: 1px solid var(--border);
  scrollbar-width: none;

  &__item {
    flex: none;
    padding: 6px 14px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: transparent;
    color: var(--foreground);
    font-size: 14px;
    white-space: nowrap;

    &--active {
      border-color: var(--primary);
      background: var(--primary);
      color: var(--primary-foreground);
    }
  }
}
</style>
