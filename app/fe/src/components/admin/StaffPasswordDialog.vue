<script setup lang="ts">
import { ref } from 'vue'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import { useFormErrors } from '@/lib/formErrors'
import { MIN_PASSWORD, resetStaffPassword, type StaffMember } from '@/lib/staff'

const props = defineProps<{ member: StaffMember }>()
const emit = defineEmits<{ done: []; close: [] }>()

const password = ref('')
const again = ref('')
const errs = useFormErrors()
const busy = ref(false)

async function submit() {
  if (busy.value) return
  errs.clear()
  if (password.value.length < MIN_PASSWORD) {
    errs.errors.password = [`Mật khẩu tối thiểu ${MIN_PASSWORD} ký tự.`]
    return
  }
  if (password.value !== again.value) {
    errs.errors.again = ['Mật khẩu nhập lại không khớp.']
    return
  }
  busy.value = true
  try {
    await resetStaffPassword(props.member.id, password.value)
    password.value = ''
    again.value = ''
    emit('done')
  } catch (e) {
    errs.setFromError(e)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="sora-staff-password__backdrop" @keydown.esc="emit('close')">
    <form
      class="sora-staff-password"
      role="dialog"
      aria-modal="true"
      aria-label="Đặt lại mật khẩu"
      novalidate
      @submit.prevent="submit"
    >
      <h2 class="sora-staff-password__title">Đặt lại mật khẩu cho {{ member.name }}</h2>
      <label class="sora-staff-password__field">
        <span>Mật khẩu mới</span>
        <input
          v-model="password"
          name="password"
          type="password"
          autocomplete="new-password"
          class="sora-staff-password__input"
          @input="errs.clearField('password')"
        />
        <FieldError :errors="errs.all('password')" />
      </label>
      <label class="sora-staff-password__field">
        <span>Nhập lại mật khẩu</span>
        <input
          v-model="again"
          name="again"
          type="password"
          autocomplete="new-password"
          class="sora-staff-password__input"
          @input="errs.clearField('again')"
        />
        <FieldError :errors="errs.all('again')" />
      </label>
      <p
        v-if="errs.message.value && Object.keys(errs.errors).length === 0"
        class="sora-staff-password__error"
        role="alert"
      >
        {{ errs.message.value }}
      </p>
      <div class="sora-staff-password__actions">
        <Button type="button" variant="outline" @click="emit('close')">Hủy</Button>
        <Button type="submit" :disabled="busy">{{ busy ? 'Đang lưu…' : 'Đặt lại' }}</Button>
      </div>
    </form>
  </div>
</template>

<style scoped lang="scss">
.sora-staff-password {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  width: calc(100% - 2rem);
  max-width: 24rem;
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

  &__field {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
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
