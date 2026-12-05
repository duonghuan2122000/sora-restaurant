<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import { useFormErrors, orphans } from '@/lib/formErrors'
import {
  FILTER_ROLES,
  ROLE_LABELS,
  STATIONS,
  STATION_LABELS,
  createStaff,
  emptyStaffInput,
  staffToInput,
  updateStaff,
  validateStaff,
  type BranchOption,
  type StaffMember,
  type StaffRole,
} from '@/lib/staff'

const props = defineProps<{
  /** Nhân viên cần sửa; không có = tạo mới. */
  member?: StaffMember | null
  branches: BranchOption[]
  actorRole: 'owner' | 'manager'
}>()
const emit = defineEmits<{ saved: [StaffMember]; close: [] }>()

const FIELDS = ['name', 'email', 'phone', 'password', 'role', 'branches', 'stations']
const mode = computed(() => (props.member ? 'edit' : 'create'))
const isOwner = computed(() => props.actorRole === 'owner')
const roles = computed<StaffRole[]>(() =>
  isOwner.value ? FILTER_ROLES : FILTER_ROLES.filter((r) => r !== 'manager'),
)
const form = reactive(props.member ? staffToInput(props.member) : emptyStaffInput())
const errs = useFormErrors()
const busy = ref(false)
const isKitchen = computed(() => form.role === 'kitchen')
const canChangeRole = computed(() => mode.value === 'create' || isOwner.value)
const extra = computed(() => orphans(errs.errors, FIELDS))

// Bếp chỉ làm một chi nhánh: đổi sang bếp thì giữ chi nhánh đầu tiên.
watch(
  () => form.role,
  (role) => {
    if (role === 'kitchen' && form.branches.length > 1) form.branches = form.branches.slice(0, 1)
    if (role !== 'kitchen') form.station = ''
  },
)

function toggleBranch(id: number) {
  errs.clearField('branches')
  if (isKitchen.value) {
    form.branches = [id]
  } else {
    form.branches = form.branches.includes(id)
      ? form.branches.filter((b) => b !== id)
      : [...form.branches, id]
  }
}

async function submit() {
  if (busy.value) return
  errs.clear()
  const local = validateStaff(form, mode.value)
  if (Object.keys(local).length > 0) {
    Object.assign(errs.errors, local)
    return
  }
  busy.value = true
  try {
    const saved = props.member
      ? await updateStaff(props.member.id, form, canChangeRole.value)
      : await createStaff(form)
    emit('saved', saved)
  } catch (e) {
    errs.setFromError(e)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="sora-staff-form__backdrop" @keydown.esc="emit('close')">
    <form
      class="sora-staff-form"
      role="dialog"
      aria-modal="true"
      :aria-label="member ? 'Sửa nhân viên' : 'Thêm nhân viên'"
      novalidate
      @submit.prevent="submit"
    >
      <h2 class="sora-staff-form__title">{{ member ? 'Sửa nhân viên' : 'Thêm nhân viên' }}</h2>

      <label class="sora-staff-form__field">
        <span>Tên</span>
        <input
          v-model="form.name"
          name="name"
          class="sora-staff-form__input"
          @input="errs.clearField('name')"
        />
        <FieldError :errors="errs.all('name')" />
      </label>
      <label class="sora-staff-form__field">
        <span>Email</span>
        <input
          v-model="form.email"
          name="email"
          type="email"
          class="sora-staff-form__input"
          @input="errs.clearField('email')"
        />
        <FieldError :errors="errs.all('email')" />
      </label>
      <label class="sora-staff-form__field">
        <span>Số điện thoại</span>
        <input
          v-model="form.phone"
          name="phone"
          type="tel"
          class="sora-staff-form__input"
          @input="errs.clearField('phone')"
        />
        <FieldError :errors="errs.all('phone')" />
      </label>
      <label v-if="mode === 'create'" class="sora-staff-form__field">
        <span>Mật khẩu khởi tạo</span>
        <input
          v-model="form.password"
          name="password"
          type="password"
          autocomplete="new-password"
          class="sora-staff-form__input"
          @input="errs.clearField('password')"
        />
        <FieldError :errors="errs.all('password')" />
      </label>
      <label class="sora-staff-form__field">
        <span>Vai trò</span>
        <select
          v-model="form.role"
          name="role"
          class="sora-staff-form__input"
          :disabled="!canChangeRole"
          @change="errs.clearField('role')"
        >
          <option v-for="r in roles" :key="r" :value="r">{{ ROLE_LABELS[r] }}</option>
        </select>
        <FieldError :errors="errs.all('role')" />
      </label>

      <fieldset class="sora-staff-form__field">
        <legend>Chi nhánh</legend>
        <label v-for="b in branches" :key="b.id" class="sora-staff-form__check">
          <input
            :type="isKitchen ? 'radio' : 'checkbox'"
            name="branches"
            :checked="form.branches.includes(b.id)"
            @change="toggleBranch(b.id)"
          />
          {{ b.name }}
        </label>
        <FieldError :errors="errs.all('branches')" />
      </fieldset>

      <label v-if="isKitchen" class="sora-staff-form__field">
        <span>Trạm</span>
        <select
          v-model="form.station"
          name="station"
          class="sora-staff-form__input"
          @change="errs.clearField('stations')"
        >
          <option value="">Chọn trạm</option>
          <option v-for="s in STATIONS" :key="s" :value="s">{{ STATION_LABELS[s] }}</option>
        </select>
        <FieldError :errors="errs.all('stations')" />
      </label>

      <FieldError :errors="extra" />
      <p
        v-if="errs.message.value && extra.length === 0 && Object.keys(errs.errors).length === 0"
        class="sora-staff-form__error"
        role="alert"
      >
        {{ errs.message.value }}
      </p>

      <div class="sora-staff-form__actions">
        <Button type="button" variant="outline" @click="emit('close')">Hủy</Button>
        <Button type="submit" :disabled="busy">{{ busy ? 'Đang lưu…' : 'Lưu' }}</Button>
      </div>
    </form>
  </div>
</template>

<style scoped lang="scss">
.sora-staff-form {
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

  &__field {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    margin: 0;
    padding: 0;
    border: 0;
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

  &__check {
    display: flex;
    align-items: center;
    gap: 0.5rem;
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
