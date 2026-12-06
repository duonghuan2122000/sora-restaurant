<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ApiError } from '@/lib/api'
import { Button } from '@/components/ui/button'
import { scanErrorMessage, useCustomerSessionStore } from '@/stores/customerSession'

const route = useRoute()
const router = useRouter()
const store = useCustomerSessionStore()
const error = ref<string | null>(null)
const paused = ref(false)

async function start() {
  error.value = null
  paused.value = false
  try {
    await store.scan(String(route.params.token))
    await router.replace({ name: 'customer-home' })
  } catch (e) {
    paused.value = e instanceof ApiError && e.code === 'branch_unavailable'
    error.value = scanErrorMessage(e)
  }
}

onMounted(start)
</script>

<template>
  <section class="sora-scan">
    <p v-if="!error" class="sora-scan__loading">Đang mở bàn của bạn…</p>
    <div v-else class="sora-scan__error" role="alert">
      <h1 class="sora-scan__title">{{ paused ? 'Quán đang tạm nghỉ' : 'Chưa vào được thực đơn' }}</h1>
      <p class="sora-scan__message">{{ error }}</p>
      <Button variant="outline" @click="start">Thử lại</Button>
    </div>
  </section>
</template>

<style scoped lang="scss">
.sora-scan {
  padding: 48px 0;
  text-align: center;

  &__loading,
  &__message {
    color: var(--muted-foreground);
    font-size: 14px;
  }

  &__title {
    font-size: 18px;
    font-weight: 600;
  }

  &__message {
    margin: 8px 0 16px;
  }
}
</style>
