<script setup lang="ts">
import { reactive, ref } from 'vue'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import { useFormErrors } from '@/lib/formErrors'
import {
  createGroup,
  createOption,
  updateGroup,
  updateOption,
  validateGroup,
  validateOption,
  type GroupInput,
  type Option,
  type OptionGroup,
  type OptionInput,
} from '@/lib/optionGroups'

const props = defineProps<{
  mode: 'group' | 'option'
  /** Nhóm đang sửa (mode group) hoặc nhóm chứa lựa chọn (mode option). */
  group?: OptionGroup | null
  /** Lựa chọn đang sửa; không có = tạo mới. */
  option?: Option | null
}>()
const emit = defineEmits<{ saved: []; close: [] }>()

const isGroup = props.mode === 'group'
const editing = isGroup ? !!props.group : !!props.option
const title = isGroup
  ? editing ? 'Sửa nhóm tùy chọn' : 'Thêm nhóm tùy chọn'
  : editing ? 'Sửa lựa chọn' : 'Thêm lựa chọn'

const form = reactive({
  name: (isGroup ? props.group?.name : props.option?.name) ?? '',
  min_select: props.group?.min_select ?? 0,
  max_select: props.group?.max_select ?? 1,
  price_delta: props.option?.price_delta ?? 0,
})
const errs = useFormErrors()
const busy = ref(false)

async function submit() {
  if (busy.value) return
  errs.clear()
  const g: GroupInput = form
  const o: OptionInput = form
  const local = isGroup ? validateGroup(g) : validateOption(o)
  if (Object.keys(local).length > 0) {
    Object.assign(errs.errors, local)
    return
  }
  busy.value = true
  try {
    if (isGroup) await (props.group ? updateGroup(props.group.id, g) : createGroup(g))
    else if (props.option) await updateOption(props.group!.id, props.option.id, o)
    else await createOption(props.group!.id, o)
    emit('saved')
  } catch (e) {
    errs.setFromError(e)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="sora-option-form__backdrop" @keydown.esc="emit('close')">
    <form class="sora-option-form" role="dialog" aria-modal="true" :aria-label="title" novalidate @submit.prevent="submit">
      <h2 class="sora-option-form__title">{{ title }}</h2>

      <label class="sora-option-form__field">
        <span>{{ isGroup ? 'Tên nhóm' : 'Tên lựa chọn' }}</span>
        <input v-model="form.name" name="name" class="sora-option-form__input" autocomplete="off" @input="errs.clearField('name')" />
        <FieldError :errors="errs.all('name')" />
      </label>

      <div v-if="isGroup" class="sora-option-form__row">
        <label class="sora-option-form__field">
          <span>Chọn tối thiểu</span>
          <input v-model="form.min_select" name="min_select" type="number" min="0" class="sora-option-form__input" @input="errs.clearField('min_select')" />
          <FieldError :errors="errs.all('min_select')" />
        </label>
        <label class="sora-option-form__field">
          <span>Chọn tối đa</span>
          <input v-model="form.max_select" name="max_select" type="number" min="0" class="sora-option-form__input" @input="errs.clearField('max_select')" />
          <FieldError :errors="errs.all('max_select')" />
        </label>
      </div>
      <small v-if="isGroup" class="sora-option-form__hint">Tối thiểu 0 là không bắt buộc; từ 1 trở lên là bắt buộc chọn.</small>

      <label v-else class="sora-option-form__field">
        <span>Giá cộng thêm (đ)</span>
        <input v-model="form.price_delta" name="price_delta" type="number" min="0" step="1" class="sora-option-form__input" @input="errs.clearField('price_delta')" />
        <FieldError :errors="errs.all('price_delta')" />
      </label>

      <p v-if="errs.message.value && Object.keys(errs.errors).length === 0" class="sora-option-form__error" role="alert">
        {{ errs.message.value }}
      </p>

      <div class="sora-option-form__actions">
        <Button type="button" variant="outline" @click="emit('close')">Hủy</Button>
        <Button type="submit" :disabled="busy">{{ busy ? 'Đang lưu…' : 'Lưu' }}</Button>
      </div>
    </form>
  </div>
</template>

<style scoped lang="scss">
.sora-option-form {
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

  &__row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.75rem;
  }

  &__field {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    min-width: 0;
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
