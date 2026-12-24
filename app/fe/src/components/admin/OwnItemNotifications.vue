<script setup lang="ts">
// P-08: thông báo món chờ duyệt (Owner) / kết quả duyệt (người đã gửi) qua kênh `user.{id}`.
import { computed, ref } from 'vue'
import { useAuthStore } from '@/stores/auth'
import { useUserChannel, type OwnItemDecided, type OwnItemPending } from '@/composables/useUserChannel'

interface Toast {
  id: number
  text: string
}

const auth = useAuthStore()
const userId = computed(() => auth.user?.id ?? null)
const toasts = ref<Toast[]>([])
let nextId = 0

function push(text: string) {
  const id = nextId++
  toasts.value.push({ id, text })
  setTimeout(() => {
    toasts.value = toasts.value.filter((t) => t.id !== id)
  }, 8000)
}

function dismiss(id: number) {
  toasts.value = toasts.value.filter((t) => t.id !== id)
}

useUserChannel(
  userId,
  (e: OwnItemPending) => push(`Món "${e.item_name}" đang chờ bạn duyệt.`),
  (e: OwnItemDecided) =>
    push(
      e.status === 'approved'
        ? `Món "${e.item_name}" đã được duyệt.`
        : `Món "${e.item_name}" bị từ chối${e.reject_reason ? `: ${e.reject_reason}` : '.'}`,
    ),
)
</script>

<template>
  <div class="sora-own-item-toasts" role="status" aria-live="polite">
    <p v-for="t in toasts" :key="t.id" class="sora-own-item-toasts__item">
      {{ t.text }}
      <button class="sora-own-item-toasts__close" aria-label="Đóng thông báo" @click="dismiss(t.id)">×</button>
    </p>
  </div>
</template>

<style scoped lang="scss">
.sora-own-item-toasts {
  position: fixed;
  right: 1rem;
  bottom: 1rem;
  z-index: 50;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  max-width: 20rem;

  &__item {
    display: flex;
    align-items: flex-start;
    gap: 0.5rem;
    padding: 0.625rem 0.75rem;
    font-size: 0.875rem;
    color: var(--card-foreground);
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    box-shadow: 0 2px 8px rgb(0 0 0 / 15%);
  }

  &__close {
    margin-left: auto;
    color: inherit;
    cursor: pointer;
    background: none;
    border: none;
  }
}
</style>
