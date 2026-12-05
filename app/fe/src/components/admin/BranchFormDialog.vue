<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import { useFormErrors, orphans } from '@/lib/formErrors'
import {
  branchToInput,
  createBranch,
  emptyBranchInput,
  updateBranch,
  validateBranch,
  type Branch,
} from '@/lib/branches'

const props = defineProps<{
  /** Chi nhánh cần sửa; không có = tạo mới. */
  branch?: Branch | null
}>()
const emit = defineEmits<{ saved: [Branch]; close: [] }>()

const FIELDS = ['code', 'name', 'address', 'phone']
const form = reactive(props.branch ? branchToInput(props.branch) : emptyBranchInput())
const errs = useFormErrors()
const busy = ref(false)
const extra = computed(() => orphans(errs.errors, FIELDS))

async function submit() {
  if (busy.value) return
  errs.clear()
  const local = validateBranch(form)
  if (Object.keys(local).length > 0) {
    Object.assign(errs.errors, local)
    return
  }
  busy.value = true
  try {
    const saved = props.branch ? await updateBranch(props.branch.id, form) : await createBranch(form)
    emit('saved', saved)
  } catch (e) {
    errs.setFromError(e)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="sora-branch-form__backdrop" @keydown.esc="emit('close')">
    <form
      class="sora-branch-form"
      role="dialog"
      aria-modal="true"
      :aria-label="branch ? 'Sửa chi nhánh' : 'Thêm chi nhánh'"
      novalidate
      @submit.prevent="submit"
    >
      <h2 class="sora-branch-form__title">{{ branch ? 'Sửa chi nhánh' : 'Thêm chi nhánh' }}</h2>

      <label class="sora-branch-form__field">
        <span>Mã chi nhánh</span>
        <input
          v-model="form.code"
          name="code"
          class="sora-branch-form__input"
          autocomplete="off"
          @input="errs.clearField('code')"
        />
        <small class="sora-branch-form__hint">
          Dùng trong đường dẫn: chữ thường, số, dấu gạch ngang (ví dụ sora-q1).
        </small>
        <FieldError :errors="errs.all('code')" />
      </label>
      <label class="sora-branch-form__field">
        <span>Tên chi nhánh</span>
        <input
          v-model="form.name"
          name="name"
          class="sora-branch-form__input"
          @input="errs.clearField('name')"
        />
        <FieldError :errors="errs.all('name')" />
      </label>
      <label class="sora-branch-form__field">
        <span>Địa chỉ</span>
        <input
          v-model="form.address"
          name="address"
          class="sora-branch-form__input"
          @input="errs.clearField('address')"
        />
        <FieldError :errors="errs.all('address')" />
      </label>
      <label class="sora-branch-form__field">
        <span>Số điện thoại</span>
        <input
          v-model="form.phone"
          name="phone"
          type="tel"
          class="sora-branch-form__input"
          @input="errs.clearField('phone')"
        />
        <FieldError :errors="errs.all('phone')" />
      </label>

      <FieldError :errors="extra" />
      <p
        v-if="errs.message.value && extra.length === 0 && Object.keys(errs.errors).length === 0"
        class="sora-branch-form__error"
        role="alert"
      >
        {{ errs.message.value }}
      </p>

      <div class="sora-branch-form__actions">
        <Button type="button" variant="outline" @click="emit('close')">Hủy</Button>
        <Button type="submit" :disabled="busy">{{ busy ? 'Đang lưu…' : 'Lưu' }}</Button>
      </div>
    </form>
  </div>
</template>

<style scoped lang="scss">
.sora-branch-form {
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

  &__field {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    margin: 0;
    font-size: 0.875rem;
  }

  &__hint {
    color: var(--muted-foreground);
  }

  &__input {
    width: 100%;
    padding: 0.5rem 0.75rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--background);
    color: var(--foreground);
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
