<script setup lang="ts">
import { ref } from 'vue'
import { Button } from '@/components/ui/button'
import { CANCEL_REASON_MAX, CANCEL_REASONS, validateCancelReason } from '@/lib/serviceBatches'

const props = defineProps<{
  /** Tên + số lượng món để hiện trong tiêu đề. */
  label: string
  /** Món đang làm: bắt buộc lý do (BR-09). */
  required: boolean
  busy?: boolean
  /** Lỗi từ server do cha truyền vào. */
  error?: string
}>()
const emit = defineEmits<{ confirm: [reason: string | null]; close: [] }>()

const reason = ref('')
const localError = ref('')

function submit() {
  if (props.busy) return
  const msg = validateCancelReason(reason.value, props.required)
  localError.value = msg ?? ''
  if (msg) return
  emit('confirm', reason.value.trim() || null)
}
</script>

<template>
  <div class="sora-cancel-item__backdrop" @keydown.esc="emit('close')">
    <div class="sora-cancel-item" role="dialog" aria-modal="true" aria-label="Hủy món">
      <h2 class="sora-cancel-item__title">Hủy món</h2>
      <p class="sora-cancel-item__item">{{ label }}</p>
      <p class="sora-cancel-item__hint">
        {{ required ? 'Món đang làm: bắt buộc chọn hoặc nhập lý do.' : 'Lý do không bắt buộc.' }}
      </p>
      <div class="sora-cancel-item__chips">
        <Button
          v-for="r in CANCEL_REASONS"
          :key="r"
          type="button"
          size="sm"
          variant="outline"
          :aria-pressed="reason === r"
          data-testid="cancel-reason-chip"
          @click="reason = r; localError = ''"
        >
          {{ r }}
        </Button>
      </div>
      <label class="sora-cancel-item__field">
        <span>Lý do khác (tối đa {{ CANCEL_REASON_MAX }} ký tự)</span>
        <textarea
          v-model="reason"
          :maxlength="CANCEL_REASON_MAX"
          rows="2"
          data-testid="cancel-reason-input"
          @input="localError = ''"
        />
      </label>
      <p v-if="localError || error" class="sora-cancel-item__error" role="alert" data-testid="cancel-error">
        {{ localError || error }}
      </p>
      <div class="sora-cancel-item__actions">
        <Button type="button" variant="outline" :disabled="busy" data-testid="cancel-dismiss" @click="emit('close')">
          Thôi
        </Button>
        <Button type="button" :disabled="busy" data-testid="cancel-confirm" @click="submit">
          {{ busy ? 'Đang hủy…' : 'Xác nhận hủy' }}
        </Button>
      </div>
    </div>
  </div>
</template>

<style scoped lang="scss">
.sora-cancel-item {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  width: calc(100% - 2rem);
  max-width: 26rem;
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

  &__item {
    margin: 0;
    font-weight: 500;
  }

  &__hint {
    margin: 0;
    font-size: 0.875rem;
    opacity: 0.8;
  }

  &__chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  &__field {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    font-size: 0.875rem;

    textarea {
      padding: 0.5rem;
      border: 1px solid var(--border);
      border-radius: 0.375rem;
      background: var(--card);
      color: inherit;
    }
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
