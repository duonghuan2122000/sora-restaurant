<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const email = ref('spike@sora.test')
const password = ref('')
const error = ref('')

onMounted(() => auth.fetchUser())

async function submit() {
  error.value = ''
  try {
    await auth.login(email.value, password.value)
  } catch {
    error.value = 'Đăng nhập thất bại'
  }
}
</script>

<template>
  <main class="mx-auto flex max-w-sm flex-col gap-4 p-6">
    <h1 class="text-xl font-semibold">Spike N-01 — đăng nhập cookie session</h1>

    <p data-testid="status">
      <template v-if="auth.user"
        >Đã đăng nhập: {{ auth.user.name }} ({{ auth.user.email }})</template
      >
      <template v-else>Chưa đăng nhập</template>
    </p>

    <form v-if="!auth.user" class="flex flex-col gap-2" @submit.prevent="submit">
      <input v-model="email" type="email" placeholder="Email" class="rounded border p-2" />
      <input v-model="password" type="password" placeholder="Mật khẩu" class="rounded border p-2" />
      <button type="submit" class="rounded bg-black p-2 text-white">Đăng nhập</button>
      <p v-if="error" class="text-red-600" data-testid="error">{{ error }}</p>
    </form>

    <button v-else class="rounded border p-2" @click="auth.logout()">Đăng xuất</button>
  </main>
</template>
