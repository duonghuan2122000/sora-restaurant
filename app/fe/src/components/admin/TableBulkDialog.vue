<template>
  <div class="sora-table-bulk__backdrop" @keydown.esc="emit('close')">
    <form
      class="sora-table-bulk"
      role="dialog"
      aria-modal="true"
      aria-label="Tạo bàn hàng loạt"
      novalidate
      @submit.prevent="submit"
    >
      <h2 class="sora-table-bulk__title">Tạo bàn hàng loạt</h2>

      <label class="sora-table-bulk__field">
        <span>Khu vực</span>
        <select
          v-model="form.areaId"
          name="area_id"
          class="sora-table-bulk__input"
          @change="errs.clearField('area_id')"
        >
          <option :value="null" disabled>Chọn khu vực</option>
          <option v-for="a in areas" :key="a.id" :value="a.id">{{ a.name }}</option>
        </select>
        <FieldError :errors="errs.all('area_id')" />
      </label>

      <label class="sora-table-bulk__field">
        <span>Tiền tố</span>
        <input
          v-model="form.prefix"
          name="prefix"
          class="sora-table-bulk__input"
          autocomplete="off"
          @input="errs.clearField('prefix')"
        />
        <FieldError :errors="errs.all('prefix')" />
      </label>

      <div class="sora-table-bulk__range">
        <label class="sora-table-bulk__field">
          <span>Từ số</span>
          <input
            v-model="form.from"
            name="from"
            inputmode="numeric"
            class="sora-table-bulk__input"
            @input="errs.clearField('from')"
          />
          <FieldError :errors="errs.all('from')" />
        </label>
        <label class="sora-table-bulk__field">
          <span>Đến số</span>
          <input
            v-model="form.to"
            name="to"
            inputmode="numeric"
            class="sora-table-bulk__input"
            @input="errs.clearField('to')"
          />
          <FieldError :errors="errs.all('to')" />
        </label>
      </div>

      <p class="sora-table-bulk__preview" data-testid="preview">{{ preview }}</p>

      <FieldError :errors="errs.all('names')" />
      <FieldError :errors="extra" />
      <p
        v-if="errs.message.value && extra.length === 0 && errs.all('names').length === 0"
        class="sora-table-bulk__error"
        role="alert"
      >
        {{ errs.message.value }}
      </p>

      <div class="sora-table-bulk__actions">
        <Button type="button" variant="outline" @click="emit('close')">Hủy</Button>
        <Button type="submit" :disabled="busy">{{ busy ? 'Đang tạo…' : 'Tạo bàn' }}</Button>
      </div>
    </form>
  </div>
</template>

<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import type { Area } from '@/lib/areas'
import { orphans, useFormErrors } from '@/lib/formErrors'
import {
  bulkCreateTables,
  buildTableNames,
  emptyBulkInput,
  validateBulkTables,
  type Table,
} from '@/lib/tables'

const props = defineProps<{ branchId: number; areas: Area[] }>()
const emit = defineEmits<{ saved: [Table[]]; close: [] }>()

const FIELDS = ['area_id', 'prefix', 'from', 'to', 'names']
const form = reactive({ ...emptyBulkInput(), areaId: props.areas[0]?.id ?? null })
const errs = useFormErrors()
const busy = ref(false)
const extra = computed(() => orphans(errs.errors, FIELDS))

const preview = computed(() => {
  const names = buildTableNames(form.prefix, Number(form.from), Number(form.to))
  if (names.length === 0 || Object.keys(validateBulkTables(form)).length > 0) return ''
  return `Sẽ tạo ${names.length} bàn: ${names[0]} … ${names[names.length - 1]}`
})

async function submit() {
  if (busy.value) return
  errs.clear()
  const local = validateBulkTables(form)
  if (Object.keys(local).length > 0) {
    Object.assign(errs.errors, local)
    return
  }
  busy.value = true
  try {
    const names = buildTableNames(form.prefix, Number(form.from), Number(form.to))
    const created = await bulkCreateTables(props.branchId, form.areaId!, names)
    emit('saved', created)
  } catch (e) {
    errs.setFromError(e)
  } finally {
    busy.value = false
  }
}
</script>

<style scoped lang="scss">
.sora-table-bulk {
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
    max-width: 26rem;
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
    font-size: 1.125rem;
    font-weight: 600;
  }

  &__field {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    font-size: 0.875rem;
  }

  &__range {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.75rem;
  }

  &__input {
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    padding: 0.5rem 0.625rem;
    background: var(--background);
    color: var(--foreground);
  }

  &__preview {
    font-size: 0.875rem;
    color: var(--muted-foreground);
  }

  &__error {
    color: var(--destructive);
    font-size: 0.875rem;
  }

  &__actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
  }
}
</style>
