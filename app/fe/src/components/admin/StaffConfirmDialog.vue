<script setup lang="ts">
import { ref } from 'vue'
import { Button } from '@/components/ui/button'
import { ApiError } from '@/lib/api'

const props = defineProps<{
  title: string
  message: string
  confirmLabel: string
  /** Thực hiện thao tác; ném `ApiError` khi lỗi. */
  action: () => Promise<void>
}>()
const emit = defineEmits<{ done: []; close: [] }>()

const busy = ref(false)
const error = ref('')

async function confirm() {
  if (busy.value) return
  busy.value = true
  error.value = ''
  try {
    await props.action()
    emit('done')
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="sora-staff-confirm__backdrop" @keydown.esc="emit('close')">
    <div class="sora-staff-confirm" role="alertdialog" aria-modal="true" :aria-label="title">
      <h2 class="sora-staff-confirm__title">{{ title }}</h2>
      <p>{{ message }}</p>
      <p v-if="error" class="sora-staff-confirm__error" role="alert">{{ error }}</p>
      <div class="sora-staff-confirm__actions">
        <Button variant="outline" @click="emit('close')">Hủy</Button>
        <Button :disabled="busy" @click="confirm">{{ busy ? 'Đang xử lý…' : confirmLabel }}</Button>
      </div>
    </div>
  </div>
</template>

<style scoped lang="scss">
.sora-staff-confirm {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  width: calc(100% - 2rem);
  max-width: 24rem;
  padding: 1rem;
  border-radius: var(--radius-lg);
  background: var(--background);
  color: var(--foreground);

  &__backdrop {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgb(0 0 0 / 0.5);
  }

  &__title {
    margin: 0;
    font-size: 1.125rem;
    font-weight: 600;
  }

  &__error {
    margin: 0;
    color: var(--destructive, #dc2626);
    font-size: 0.875rem;
  }

  &__actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
  }
}
</style>
