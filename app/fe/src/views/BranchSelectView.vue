<script setup lang="ts">
import { useRoute, useRouter } from 'vue-router'
import { Button } from '@/components/ui/button'
import LogoutButton from '@/components/LogoutButton.vue'
import ThemeToggle from '@/components/ThemeToggle.vue'
import { homeFor, safeRedirect } from '@/router/guard'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const route = useRoute()
const router = useRouter()

async function choose(id: number) {
  auth.selectBranch(id)
  const target = safeRedirect(route.query.redirect) ?? (auth.user ? homeFor(auth.user) : '/admin')
  await router.replace(target)
}
</script>

<template>
  <div class="sora-branch-picker">
    <ThemeToggle class="sora-branch-picker__theme" compact />
    <section class="sora-branch-picker__card">
      <h1 class="sora-branch-picker__title">Chọn chi nhánh làm việc</h1>
      <template v-if="auth.branches.length > 0">
        <p class="sora-branch-picker__hint">
          Bạn được giao nhiều chi nhánh. Chọn một chi nhánh để bắt đầu.
        </p>
        <ul class="sora-branch-picker__list">
          <li v-for="b in auth.branches" :key="b.id">
            <Button
              class="sora-branch-picker__item"
              variant="outline"
              data-testid="branch-option"
              @click="choose(b.id)"
            >
              {{ b.name }}
            </Button>
          </li>
        </ul>
      </template>
      <p v-else class="sora-branch-picker__hint" data-testid="no-branch">
        Tài khoản chưa được giao chi nhánh, vui lòng liên hệ chủ chuỗi.
      </p>
      <LogoutButton class="sora-branch-picker__logout" />
    </section>
  </div>
</template>

<style scoped lang="scss">
.sora-branch-picker {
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
    top: 1rem;
    right: 1rem;
  }

  &__card {
    display: flex;
    width: 100%;
    max-width: 26rem;
    flex-direction: column;
    gap: 1rem;
    padding: 1.5rem;
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
  }

  &__title {
    font-size: 1.25rem;
    font-weight: 600;
  }

  &__hint {
    font-size: 0.875rem;
    color: var(--muted-foreground);
  }

  &__list {
    display: flex;
    max-height: 60svh;
    flex-direction: column;
    gap: 0.5rem;
    overflow-y: auto;
    list-style: none;
  }

  &__item {
    width: 100%;
    min-height: 2.75rem;
    justify-content: flex-start;
  }

  &__logout {
    align-self: flex-start;
  }
}
</style>
