<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { LogOut } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const router = useRouter()
const busy = ref(false)

async function logout() {
  busy.value = true
  try {
    await auth.logout()
  } catch {
    // Store đã được xóa trong logout(); vẫn đưa người dùng về màn đăng nhập.
  } finally {
    busy.value = false
  }
  await router.replace({ name: 'login' })
}
</script>

<template>
  <Button
    class="sora-logout"
    variant="outline"
    size="sm"
    :disabled="busy"
    data-testid="logout"
    @click="logout"
  >
    <LogOut />
    <span class="sora-logout__label">Đăng xuất</span>
  </Button>
</template>

<style scoped lang="scss">
.sora-logout {
  &__label {
    display: none;

    @media (min-width: 640px) {
      display: inline;
    }
  }
}
</style>
