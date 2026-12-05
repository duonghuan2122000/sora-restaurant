<script setup lang="ts">
import { ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import ThemeToggle from '@/components/ThemeToggle.vue'
import { useFormErrors } from '@/lib/formErrors'
import { homeFor, safeRedirect } from '@/router/guard'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const route = useRoute()
const router = useRouter()
const form = useFormErrors()

const login = ref('')
const password = ref('')
const busy = ref(false)

async function submit() {
  if (busy.value) return
  form.clear()
  if (login.value.trim() === '') form.errors.login = ['Vui lòng nhập số điện thoại hoặc email.']
  if (password.value === '') form.errors.password = ['Vui lòng nhập mật khẩu.']
  if (form.hasErrors.value) return

  busy.value = true
  try {
    await auth.login(login.value.trim(), password.value)
    const target = safeRedirect(route.query.redirect) ?? (auth.user ? homeFor(auth.user) : '/admin')
    await router.replace(target)
  } catch (error) {
    form.setFromError(error)
    password.value = ''
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="sora-login">
    <ThemeToggle class="sora-login__theme" compact />
    <form class="sora-login__card" novalidate @submit.prevent="submit">
      <h1 class="sora-login__title">Đăng nhập</h1>
      <p class="sora-login__hint">Dành cho nhân viên, bếp, quản lý và chủ chuỗi.</p>

      <div class="sora-login__field">
        <label for="sora-login-login">Số điện thoại hoặc email</label>
        <input
          id="sora-login-login"
          v-model="login"
          class="sora-login__input"
          type="text"
          autocomplete="username"
          inputmode="email"
          @input="form.clearField('login')"
        />
        <FieldError :errors="form.all('login')" />
      </div>

      <div class="sora-login__field">
        <label for="sora-login-password">Mật khẩu</label>
        <input
          id="sora-login-password"
          v-model="password"
          class="sora-login__input"
          type="password"
          autocomplete="current-password"
          @input="form.clearField('password')"
        />
        <FieldError :errors="form.all('password')" />
      </div>

      <p
        v-if="form.message.value && !form.all('login').length && !form.all('password').length"
        class="sora-login__error"
        role="alert"
        data-testid="login-error"
      >
        {{ form.message.value }}
      </p>

      <Button type="submit" class="sora-login__submit" :disabled="busy">
        {{ busy ? 'Đang đăng nhập…' : 'Đăng nhập' }}
      </Button>
    </form>
  </div>
</template>

<style scoped lang="scss">
.sora-login {
  position: relative;
  display: flex;
  min-height: 100svh;
  align-items: center;
  justify-content: center;
  padding: 1rem;
  background: var(--background);
  color: var(--foreground);

  &__theme {
    position: absolute;
    top: 0.75rem;
    right: 0.75rem;
  }

  &__card {
    display: flex;
    width: 100%;
    max-width: 24rem;
    flex-direction: column;
    gap: 1rem;
    padding: 1.5rem;
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
  }

  &__title {
    font-size: 1.5rem;
    font-weight: 600;
  }

  &__hint {
    color: var(--muted-foreground);
    font-size: 0.875rem;
  }

  &__field {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
    font-size: 0.875rem;
  }

  &__input {
    height: 2.5rem;
    padding: 0 0.75rem;
    background: var(--background);
    border: 1px solid var(--input);
    border-radius: var(--radius-md);
    font-size: 1rem;

    &:focus-visible {
      outline: 2px solid var(--ring);
      outline-offset: 1px;
    }
  }

  &__error {
    color: var(--destructive, #dc2626);
    font-size: 0.875rem;
  }

  &__submit {
    width: 100%;
  }
}
</style>
