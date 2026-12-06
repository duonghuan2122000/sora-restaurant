<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import { useFormErrors, orphans } from '@/lib/formErrors'
import {
  areaToInput,
  createArea,
  emptyAreaInput,
  updateArea,
  validateArea,
  type Area,
} from '@/lib/areas'

const props = defineProps<{
  branchId: number
  /** Khu vực cần sửa; không có = tạo mới. */
  area?: Area | null
}>()
const emit = defineEmits<{ saved: [Area]; close: [] }>()

const FIELDS = ['name']
const form = reactive(props.area ? areaToInput(props.area) : emptyAreaInput())
const errs = useFormErrors()
const busy = ref(false)
const extra = computed(() => orphans(errs.errors, FIELDS))

async function submit() {
  if (busy.value) return
  errs.clear()
  const local = validateArea(form)
  if (Object.keys(local).length > 0) {
    Object.assign(errs.errors, local)
    return
  }
  busy.value = true
  try {
    const saved = props.area
      ? await updateArea(props.branchId, props.area.id, form)
      : await createArea(props.branchId, form)
    emit('saved', saved)
  } catch (e) {
    errs.setFromError(e)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="sora-area-form__backdrop" @keydown.esc="emit('close')">
    <form
      class="sora-area-form"
      role="dialog"
      aria-modal="true"
      :aria-label="area ? 'Sửa khu vực' : 'Thêm khu vực'"
      novalidate
      @submit.prevent="submit"
    >
      <h2 class="sora-area-form__title">{{ area ? 'Sửa khu vực' : 'Thêm khu vực' }}</h2>

      <label class="sora-area-form__field">
        <span>Tên khu vực</span>
        <input
          v-model="form.name"
          name="name"
          class="sora-area-form__input"
          autocomplete="off"
          @input="errs.clearField('name')"
        />
        <FieldError :errors="errs.all('name')" />
      </label>

      <FieldError :errors="extra" />
      <p
        v-if="errs.message.value && extra.length === 0 && Object.keys(errs.errors).length === 0"
        class="sora-area-form__error"
        role="alert"
      >
        {{ errs.message.value }}
      </p>

      <div class="sora-area-form__actions">
        <Button type="button" variant="outline" @click="emit('close')">Hủy</Button>
        <Button type="submit" :disabled="busy">{{ busy ? 'Đang lưu…' : 'Lưu' }}</Button>
      </div>
    </form>
  </div>
</template>

<style scoped lang="scss">
.sora-area-form {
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
    max-width: 24rem;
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
