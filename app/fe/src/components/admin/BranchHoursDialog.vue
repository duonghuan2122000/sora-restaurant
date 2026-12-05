<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import { ApiError } from '@/lib/api'
import { orphans, useFormErrors } from '@/lib/formErrors'
import {
  WEEKDAYS,
  fetchBranchHours,
  hoursToForm,
  isValidDate,
  saveBranchHours,
  validateHours,
  type HoursForm,
} from '@/lib/branchHours'
import type { Branch } from '@/lib/branches'

const props = defineProps<{ branch: Branch; canEdit: boolean }>()
const emit = defineEmits<{ saved: []; close: [] }>()

const form = reactive<HoursForm>({
  configured: false,
  days: { mon: [], tue: [], wed: [], thu: [], fri: [], sat: [], sun: [] },
  holidays: [],
})
const loading = ref(true)
const loadError = ref('')
const busy = ref(false)
const newHoliday = ref('')
const errs = useFormErrors()
const fields = [...WEEKDAYS.map((d) => `opening_hours.${d.key}`), 'holidays']
const extra = computed(() => orphans(errs.errors, fields))

onMounted(async () => {
  try {
    Object.assign(form, hoursToForm(await fetchBranchHours(props.branch.id)))
  } catch (e) {
    loadError.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    loading.value = false
  }
})

function addShift(key: (typeof WEEKDAYS)[number]['key']) {
  form.days[key].push({ open: '08:00', close: '22:00' })
  errs.clearField(`opening_hours.${key}`)
}

function addHoliday() {
  const d = newHoliday.value.trim()
  if (!isValidDate(d)) {
    errs.errors.holidays = ['Ngày nghỉ cần dạng YYYY-MM-DD (ví dụ 2027-01-01).']
    return
  }
  if (!form.holidays.includes(d)) form.holidays = [...form.holidays, d].sort()
  newHoliday.value = ''
  errs.clearField('holidays')
}

async function submit() {
  if (busy.value || !props.canEdit) return
  errs.clear()
  const local = validateHours(form)
  if (Object.keys(local).length > 0) {
    Object.assign(errs.errors, local)
    return
  }
  busy.value = true
  try {
    await saveBranchHours(props.branch.id, form)
    emit('saved')
  } catch (e) {
    errs.setFromError(e)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="sora-hours__backdrop" @keydown.esc="emit('close')">
    <form
      class="sora-hours"
      role="dialog"
      aria-modal="true"
      :aria-label="`Giờ mở cửa ${branch.name}`"
      novalidate
      @submit.prevent="submit"
    >
      <h2 class="sora-hours__title">Giờ mở cửa — {{ branch.name }}</h2>

      <p v-if="loading" role="status">Đang tải…</p>
      <p v-else-if="loadError" role="alert">{{ loadError }}</p>
      <template v-else>
        <label class="sora-hours__check">
          <input v-model="form.configured" type="checkbox" name="configured" :disabled="!canEdit" />
          <span>Đặt giờ mở cửa theo thứ (bỏ chọn = mở cả ngày)</span>
        </label>

        <fieldset v-if="form.configured" class="sora-hours__days">
          <div v-for="d in WEEKDAYS" :key="d.key" class="sora-hours__day" :data-testid="`day-${d.key}`">
            <strong>{{ d.label }}</strong>
            <p v-if="form.days[d.key].length === 0" class="sora-hours__rest">Nghỉ cả ngày</p>
            <div v-for="(shift, i) in form.days[d.key]" :key="i" class="sora-hours__shift">
              <input v-model="shift.open" type="time" :disabled="!canEdit" :aria-label="`${d.label} mở`" />
              <span>–</span>
              <input v-model="shift.close" type="time" :disabled="!canEdit" :aria-label="`${d.label} đóng`" />
              <Button
                v-if="canEdit"
                type="button"
                variant="outline"
                size="sm"
                @click="form.days[d.key].splice(i, 1)"
              >
                Xóa ca
              </Button>
            </div>
            <Button v-if="canEdit" type="button" variant="outline" size="sm" @click="addShift(d.key)">
              Thêm ca
            </Button>
            <FieldError :errors="errs.all(`opening_hours.${d.key}`)" />
          </div>
        </fieldset>

        <div class="sora-hours__holidays">
          <strong>Ngày nghỉ</strong>
          <p v-if="form.holidays.length === 0" class="sora-hours__rest">Chưa có ngày nghỉ.</p>
          <ul>
            <li v-for="h in form.holidays" :key="h" data-testid="holiday">
              {{ h }}
              <Button
                v-if="canEdit"
                type="button"
                variant="outline"
                size="sm"
                @click="form.holidays = form.holidays.filter((x) => x !== h)"
              >
                Bỏ
              </Button>
            </li>
          </ul>
          <div v-if="canEdit" class="sora-hours__shift">
            <input v-model="newHoliday" type="date" name="holiday" aria-label="Ngày nghỉ mới" />
            <Button type="button" variant="outline" size="sm" @click="addHoliday">Thêm ngày nghỉ</Button>
          </div>
          <FieldError :errors="errs.all('holidays')" />
        </div>

        <FieldError :errors="extra" />
        <p
          v-if="errs.message.value && extra.length === 0 && Object.keys(errs.errors).length === 0"
          class="sora-hours__error"
          role="alert"
        >
          {{ errs.message.value }}
        </p>
      </template>

      <div class="sora-hours__actions">
        <Button type="button" variant="outline" @click="emit('close')">{{ canEdit ? 'Hủy' : 'Đóng' }}</Button>
        <Button v-if="canEdit && !loading && !loadError" type="submit" :disabled="busy">
          {{ busy ? 'Đang lưu…' : 'Lưu' }}
        </Button>
      </div>
    </form>
  </div>
</template>

<style scoped lang="scss">
.sora-hours {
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
    max-width: 32rem;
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

  &__days {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    margin: 0;
    padding: 0;
    border: 0;
  }

  &__day {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    padding-bottom: 0.5rem;
    border-bottom: 1px solid var(--border);
    font-size: 0.875rem;
  }

  &__shift {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }

  &__rest {
    margin: 0;
    color: var(--muted-foreground);
    font-size: 0.875rem;
  }

  &__holidays ul {
    margin: 0;
    padding: 0;
    list-style: none;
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
