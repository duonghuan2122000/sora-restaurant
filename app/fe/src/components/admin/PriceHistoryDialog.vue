<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { Button } from '@/components/ui/button'
import { formatDateTime, formatVnd } from '@/lib/format'
import { fetchPriceHistory, type PriceHistoryEntry } from '@/lib/priceHistory'
import { ApiError } from '@/lib/api'

const props = defineProps<{ itemId: number; itemName: string }>()
const emit = defineEmits<{ close: [] }>()

const rows = ref<PriceHistoryEntry[]>([])
const loading = ref(true)
const error = ref('')

async function load() {
  loading.value = true
  error.value = ''
  try {
    rows.value = await fetchPriceHistory(props.itemId)
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Không tải được lịch sử giá.'
  } finally {
    loading.value = false
  }
}
onMounted(load)
</script>

<template>
  <div class="sora-price-history__backdrop" @keydown.esc="emit('close')">
    <section class="sora-price-history" role="dialog" aria-modal="true" :aria-label="`Lịch sử giá ${itemName}`">
      <h2 class="sora-price-history__title">Lịch sử giá — {{ itemName }}</h2>
      <p v-if="loading" data-testid="history-loading">Đang tải…</p>
      <div v-else-if="error" data-testid="history-error">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <p v-else-if="!rows.length" data-testid="history-empty">Chưa có thay đổi giá nào.</p>
      <ul v-else class="sora-price-history__list" data-testid="history-list">
        <li v-for="r in rows" :key="r.id" class="sora-price-history__row">
          <span class="sora-price-history__when">{{ formatDateTime(r.changed_at) }}</span>
          <span class="sora-price-history__scope">{{ r.branch_name ?? 'Giá chung' }}</span>
          <span class="sora-price-history__change">{{ formatVnd(r.old_price) }} → {{ formatVnd(r.new_price) }}</span>
          <span class="sora-price-history__by">{{ r.changed_by }}</span>
        </li>
      </ul>
      <Button variant="outline" data-testid="history-close" @click="emit('close')">Đóng</Button>
    </section>
  </div>
</template>

<style scoped lang="scss">
.sora-price-history {
  background: var(--background);
  border-radius: 0.75rem;
  padding: 1rem;
  width: min(32rem, 100%);
  max-height: 90vh;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;

  &__backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    background: rgb(0 0 0 / 0.5);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 1rem;
  }
  &__title {
    font-size: 1.125rem;
    font-weight: 600;
  }
  &__list {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  &__row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.125rem 0.5rem;
    border-bottom: 1px solid var(--border);
    padding-bottom: 0.5rem;
  }
  &__when,
  &__by {
    color: var(--muted-foreground);
    font-size: 0.875rem;
  }
  &__change {
    font-weight: 500;
  }
}
</style>
