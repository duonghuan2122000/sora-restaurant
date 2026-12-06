<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import { ApiError } from '@/lib/api'
import { orphans, useFormErrors } from '@/lib/formErrors'
import {
  fetchBranchSettings,
  saveBranchSettings,
  validateBranchSettings,
  type Branch,
  type BranchSettings,
} from '@/lib/branches'

const props = defineProps<{ branch: Branch; canEdit: boolean }>()
const emit = defineEmits<{ saved: []; close: [] }>()

const form = reactive<BranchSettings>({ ordering_enabled: true, auto_confirm: false, kitchen_alert_minutes: 15 })
const loading = ref(true)
const loadError = ref('')
const busy = ref(false)
const errs = useFormErrors()
const fields = ['ordering_enabled', 'auto_confirm', 'kitchen_alert_minutes']
const extra = () => orphans(errs.errors, fields)

onMounted(async () => {
  try {
    Object.assign(form, await fetchBranchSettings(props.branch.id))
  } catch (e) {
    loadError.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    loading.value = false
  }
})

async function submit() {
  if (busy.value || !props.canEdit) return
  errs.clear()
  const local = validateBranchSettings(form)
  if (Object.keys(local).length > 0) {
    Object.assign(errs.errors, local)
    return
  }
  busy.value = true
  try {
    await saveBranchSettings(props.branch.id, form)
    emit('saved')
  } catch (e) {
    errs.setFromError(e)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="sora-branch-settings__backdrop" @keydown.esc="emit('close')">
    <form
      class="sora-branch-settings"
      role="dialog"
      aria-modal="true"
      :aria-label="`Vận hành ${branch.name}`"
      novalidate
      @submit.prevent="submit"
    >
      <h2 class="sora-branch-settings__title">Vận hành — {{ branch.name }}</h2>

      <p v-if="loading" role="status">Đang tải…</p>
      <p v-else-if="loadError" role="alert">{{ loadError }}</p>
      <template v-else>
        <label class="sora-branch-settings__check">
          <input v-model="form.ordering_enabled" type="checkbox" name="ordering_enabled" :disabled="!canEdit" />
          <span>Cho khách tự gọi món (tắt = menu chỉ để xem)</span>
        </label>
        <FieldError :errors="errs.all('ordering_enabled')" />

        <label class="sora-branch-settings__check">
          <input v-model="form.auto_confirm" type="checkbox" name="auto_confirm" :disabled="!canEdit" />
          <span>Tự động xác nhận đơn (tắt = nhân viên xác nhận trước khi xuống bếp)</span>
        </label>
        <FieldError :errors="errs.all('auto_confirm')" />

        <label class="sora-branch-settings__field">
          <span>Ngưỡng cảnh báo bếp (phút)</span>
          <input
            v-model.number="form.kitchen_alert_minutes"
            type="number"
            name="kitchen_alert_minutes"
            min="1"
            max="240"
            :disabled="!canEdit"
          />
        </label>
        <FieldError :errors="errs.all('kitchen_alert_minutes')" />

        <FieldError :errors="extra()" />
        <p
          v-if="errs.message.value && extra().length === 0 && Object.keys(errs.errors).length === 0"
          class="sora-branch-settings__error"
          role="alert"
        >
          {{ errs.message.value }}
        </p>
      </template>

      <div class="sora-branch-settings__actions">
        <Button type="button" variant="outline" @click="emit('close')">{{ canEdit ? 'Hủy' : 'Đóng' }}</Button>
        <Button v-if="canEdit && !loading && !loadError" type="submit" :disabled="busy">
          {{ busy ? 'Đang lưu…' : 'Lưu' }}
        </Button>
      </div>
    </form>
  </div>
</template>

<style scoped lang="scss">
.sora-branch-settings {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  width: 100%;
  max-height: 100%;
  overflow-y: auto;
  padding: 1rem;
  background: var(--background);
  color: var(--foreground);

  @media (min-width: 768px) {
    max-width: 28rem;
    border-radius: var(--radius-lg);
  }

  &__backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    align-items: stretch;
    justify-content: center;
    background: rgb(0 0 0 / 0.5);

    @media (min-width: 768px) {
      align-items: center;
    }
  }

  &__title {
    margin: 0;
    font-size: 1.125rem;
    font-weight: 600;
  }

  &__check {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    font-size: 0.875rem;
  }

  &__field {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    font-size: 0.875rem;

    input {
      width: 8rem;
      padding: 0.375rem 0.5rem;
      border: 1px solid var(--border);
      border-radius: var(--radius-md);
      background: var(--background);
      color: var(--foreground);
    }
  }

  &__error {
    margin: 0;
    font-size: 0.875rem;
    color: var(--destructive);
  }

  &__actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
    margin-top: 0.5rem;
  }
}
</style>
