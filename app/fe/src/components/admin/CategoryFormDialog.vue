<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import { useFormErrors, orphans } from '@/lib/formErrors'
import {
  categoryToInput,
  createCategory,
  emptyCategoryInput,
  updateCategory,
  validateCategory,
  type Category,
} from '@/lib/categories'

const props = defineProps<{
  /** Danh mục cần sửa; không có = tạo mới. */
  category?: Category | null
}>()
const emit = defineEmits<{ saved: [Category]; close: [] }>()

const FIELDS = ['name', 'time_from', 'time_to', 'visible']
const form = reactive(props.category ? categoryToInput(props.category) : emptyCategoryInput())
const errs = useFormErrors()
const busy = ref(false)
const extra = computed(() => orphans(errs.errors, FIELDS))

async function submit() {
  if (busy.value) return
  errs.clear()
  const local = validateCategory(form)
  if (Object.keys(local).length > 0) {
    Object.assign(errs.errors, local)
    return
  }
  busy.value = true
  try {
    const saved = props.category
      ? await updateCategory(props.category.id, form)
      : await createCategory(form)
    emit('saved', saved)
  } catch (e) {
    errs.setFromError(e)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="sora-category-form__backdrop" @keydown.esc="emit('close')">
    <form
      class="sora-category-form"
      role="dialog"
      aria-modal="true"
      :aria-label="category ? 'Sửa danh mục' : 'Thêm danh mục'"
      novalidate
      @submit.prevent="submit"
    >
      <h2 class="sora-category-form__title">{{ category ? 'Sửa danh mục' : 'Thêm danh mục' }}</h2>

      <label class="sora-category-form__field">
        <span>Tên danh mục</span>
        <input
          v-model="form.name"
          name="name"
          class="sora-category-form__input"
          autocomplete="off"
          @input="errs.clearField('name')"
        />
        <FieldError :errors="errs.all('name')" />
      </label>

      <div class="sora-category-form__times">
        <label class="sora-category-form__field">
          <span>Hiển thị từ (tùy chọn)</span>
          <input
            v-model="form.time_from"
            name="time_from"
            type="time"
            class="sora-category-form__input"
            @input="errs.clearField('time_from')"
          />
          <FieldError :errors="errs.all('time_from')" />
        </label>
        <label class="sora-category-form__field">
          <span>Đến (tùy chọn)</span>
          <input
            v-model="form.time_to"
            name="time_to"
            type="time"
            class="sora-category-form__input"
            @input="errs.clearField('time_to')"
          />
          <FieldError :errors="errs.all('time_to')" />
        </label>
      </div>
      <small class="sora-category-form__hint">
        Để trống cả hai ô là hiển thị cả ngày. Giờ bắt đầu lớn hơn giờ kết thúc nghĩa là qua nửa đêm.
      </small>

      <label class="sora-category-form__check">
        <input v-model="form.visible" name="visible" type="checkbox" />
        <span>Hiển thị với khách</span>
      </label>

      <FieldError :errors="extra" />
      <p
        v-if="errs.message.value && extra.length === 0 && Object.keys(errs.errors).length === 0"
        class="sora-category-form__error"
        role="alert"
      >
        {{ errs.message.value }}
      </p>

      <div class="sora-category-form__actions">
        <Button type="button" variant="outline" @click="emit('close')">Hủy</Button>
        <Button type="submit" :disabled="busy">{{ busy ? 'Đang lưu…' : 'Lưu' }}</Button>
      </div>
    </form>
  </div>
</template>

<style scoped lang="scss">
.sora-category-form {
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

  &__times {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.75rem;
  }

  &__field {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    margin: 0;
    min-width: 0;
    font-size: 0.875rem;
  }

  &__check {
    display: flex;
    align-items: center;
    gap: 0.5rem;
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
