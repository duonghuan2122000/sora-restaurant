<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { Button } from '@/components/ui/button'
import ThemeToggle from '@/components/ThemeToggle.vue'
import { api } from '@/lib/api'

type Health = { status: string; app: string; version: string }

const health = ref<Health | null>(null)
const error = ref('')

async function check() {
  error.value = ''
  try {
    health.value = await api<Health>('/health')
  } catch (e) {
    health.value = null
    error.value = e instanceof Error ? e.message : String(e)
  }
}

onMounted(check)
</script>

<template>
  <main class="mx-auto flex min-h-svh max-w-md flex-col justify-center gap-4 p-6">
    <h1 class="text-2xl font-semibold tracking-tight">Sora Restaurant</h1>
    <p class="text-muted-foreground text-sm">
      Khung frontend trống: Vue 3 + shadcn-vue, gọi API backend.
    </p>
    <div class="rounded-lg border p-4 text-sm">
      <p v-if="health">
        Backend: <b>{{ health.status }}</b> · {{ health.app }} {{ health.version }}
      </p>
      <p v-else-if="error" class="text-destructive">Chưa gọi được backend: {{ error }}</p>
      <p v-else class="text-muted-foreground">Đang kiểm tra backend…</p>
    </div>
    <Button variant="outline" @click="check">Kiểm tra lại</Button>
    <ThemeToggle />
  </main>
</template>
