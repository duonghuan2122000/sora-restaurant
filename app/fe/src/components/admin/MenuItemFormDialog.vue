<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import { useFormErrors, orphans } from '@/lib/formErrors'
import type { Category } from '@/lib/categories'
import {
  MENU_ITEM_LABELS,
  MENU_ITEM_STATIONS,
  MENU_ITEM_STATUSES,
  createMenuItem,
  emptyMenuItemInput,
  formatItemStatus,
  formatLabel,
  formatStation,
  menuItemToInput,
  updateMenuItem,
  validateMenuItem,
  type MenuItem,
} from '@/lib/menuItems'

const props = defineProps<{
  /** Món cần sửa; không có = tạo mới. */
  item?: MenuItem | null
  categories: Category[]
}>()
const emit = defineEmits<{ saved: [MenuItem]; close: [] }>()

const FIELDS = [
  'category_id', 'name', 'price', 'compare_price', 'description',
  'labels', 'station', 'status', 'time_from', 'time_to',
]
const form = reactive(props.item ? menuItemToInput(props.item) : emptyMenuItemInput())
const errs = useFormErrors()
const busy = ref(false)
const extra = computed(() => orphans(errs.errors, FIELDS))

async function submit() {
  if (busy.value) return
  errs.clear()
  const local = validateMenuItem(form)
  if (Object.keys(local).length > 0) {
    Object.assign(errs.errors, local)
    return
  }
  busy.value = true
  try {
    const saved = props.item ? await updateMenuItem(props.item.id, form) : await createMenuItem(form)
    emit('saved', saved)
  } catch (e) {
    errs.setFromError(e)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="sora-item-form__backdrop" @keydown.esc="emit('close')">
    <form
      class="sora-item-form"
      role="dialog"
      aria-modal="true"
      :aria-label="item ? 'Sửa món' : 'Thêm món'"
      novalidate
      @submit.prevent="submit"
    >
      <h2 class="sora-item-form__title">{{ item ? 'Sửa món' : 'Thêm món' }}</h2>

      <label class="sora-item-form__field">
        <span>Tên món</span>
        <input v-model="form.name" name="name" class="sora-item-form__input" autocomplete="off" @input="errs.clearField('name')" />
        <FieldError :errors="errs.all('name')" />
      </label>

      <label class="sora-item-form__field">
        <span>Danh mục</span>
        <select v-model="form.category_id" name="category_id" class="sora-item-form__input" @change="errs.clearField('category_id')">
          <option :value="null" disabled>Chọn danh mục</option>
          <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.name }}</option>
        </select>
        <FieldError :errors="errs.all('category_id')" />
      </label>

      <div class="sora-item-form__row">
        <label class="sora-item-form__field">
          <span>Giá bán (đ)</span>
          <input v-model="form.price" name="price" inputmode="numeric" class="sora-item-form__input" @input="errs.clearField('price')" />
          <FieldError :errors="errs.all('price')" />
        </label>
        <label class="sora-item-form__field">
          <span>Giá gốc (tùy chọn)</span>
          <input v-model="form.compare_price" name="compare_price" inputmode="numeric" class="sora-item-form__input" @input="errs.clearField('compare_price')" />
          <FieldError :errors="errs.all('compare_price')" />
        </label>
      </div>
      <small class="sora-item-form__hint">Giá được làm tròn tới 1.000 đ khi lưu; 0 là món tặng kèm.</small>

      <label class="sora-item-form__field">
        <span>Mô tả (tùy chọn)</span>
        <textarea v-model="form.description" name="description" rows="3" class="sora-item-form__input" @input="errs.clearField('description')" />
        <FieldError :errors="errs.all('description')" />
      </label>

      <fieldset class="sora-item-form__labels">
        <legend>Nhãn</legend>
        <label v-for="l in MENU_ITEM_LABELS" :key="l" class="sora-item-form__check">
          <input v-model="form.labels" type="checkbox" :value="l" />
          <span>{{ formatLabel(l) }}</span>
        </label>
        <FieldError :errors="errs.all('labels')" />
      </fieldset>

      <div class="sora-item-form__row">
        <label class="sora-item-form__field">
          <span>Trạm chế biến</span>
          <select v-model="form.station" name="station" class="sora-item-form__input">
            <option v-for="s in MENU_ITEM_STATIONS" :key="s" :value="s">{{ formatStation(s) }}</option>
          </select>
          <FieldError :errors="errs.all('station')" />
        </label>
        <label class="sora-item-form__field">
          <span>Trạng thái</span>
          <select v-model="form.status" name="status" class="sora-item-form__input">
            <option v-for="s in MENU_ITEM_STATUSES" :key="s" :value="s">{{ formatItemStatus(s) }}</option>
          </select>
          <FieldError :errors="errs.all('status')" />
        </label>
      </div>

      <div class="sora-item-form__row">
        <label class="sora-item-form__field">
          <span>Bán từ (tùy chọn)</span>
          <input v-model="form.time_from" name="time_from" type="time" class="sora-item-form__input" @input="errs.clearField('time_from')" />
          <FieldError :errors="errs.all('time_from')" />
        </label>
        <label class="sora-item-form__field">
          <span>Đến (tùy chọn)</span>
          <input v-model="form.time_to" name="time_to" type="time" class="sora-item-form__input" @input="errs.clearField('time_to')" />
          <FieldError :errors="errs.all('time_to')" />
        </label>
      </div>
      <small class="sora-item-form__hint">Để trống cả hai ô là theo khung giờ của danh mục / cả ngày.</small>

      <FieldError :errors="extra" />
      <p
        v-if="errs.message.value && extra.length === 0 && Object.keys(errs.errors).length === 0"
        class="sora-item-form__error"
        role="alert"
      >
        {{ errs.message.value }}
      </p>

      <div class="sora-item-form__actions">
        <Button type="button" variant="outline" @click="emit('close')">Hủy</Button>
        <Button type="submit" :disabled="busy">{{ busy ? 'Đang lưu…' : 'Lưu' }}</Button>
      </div>
    </form>
  </div>
</template>

<style scoped lang="scss">
.sora-item-form {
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
    max-width: 34rem;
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

  &__labels {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem 1rem;
    border: 0;
    padding: 0;
    font-size: 0.875rem;
  }

  &__check {
    display: flex;
    align-items: center;
    gap: 0.375rem;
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
