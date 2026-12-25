<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { RouterLink, RouterView, useRoute, useRouter } from 'vue-router'
import { Menu, X } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import ThemeToggle from '@/components/ThemeToggle.vue'
import BranchSwitcher from '@/components/BranchSwitcher.vue'
import LogoutButton from '@/components/LogoutButton.vue'
import OwnItemNotifications from '@/components/admin/OwnItemNotifications.vue'
import { adminNav } from '@/lib/admin-nav'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const route = useRoute()
const router = useRouter()
const open = ref(false)

const items = computed(() =>
  adminNav
    .filter((item) => !item.ownerOnly || auth.user?.role === 'owner')
    .filter((item) => !item.managementOnly || ['owner', 'manager'].includes(auth.user?.role ?? ''))
    .map((item) => ({
      ...item,
      enabled:
        router.resolve(item.to).matched.length > 0 && router.resolve(item.to).name !== 'not-found',
      active: item.to === '/admin' ? route.path === '/admin' : route.path.startsWith(item.to),
    })),
)
const title = computed(() => items.value.find((i) => i.active)?.label ?? 'Quản trị')

function close() {
  open.value = false
}
function onKey(e: KeyboardEvent) {
  if (e.key === 'Escape') close()
}
function onResize() {
  if (window.innerWidth >= 768) close()
}

watch(() => route.fullPath, close)
onMounted(() => {
  window.addEventListener('keydown', onKey)
  window.addEventListener('resize', onResize)
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey)
  window.removeEventListener('resize', onResize)
})
</script>

<template>
  <div class="sora-admin">
    <div v-if="open" class="sora-admin__overlay" data-testid="overlay" @click="close" />
    <aside
      id="sora-admin-sidebar"
      class="sora-admin__sidebar"
      :class="{ 'sora-admin__sidebar--open': open }"
      aria-label="Điều hướng quản trị"
    >
      <div class="sora-admin__brand">
        <span>Sora · Quản trị</span>
        <Button
          class="sora-admin__close"
          variant="ghost"
          size="icon"
          aria-label="Đóng menu"
          @click="close"
        >
          <X />
        </Button>
      </div>
      <nav class="sora-admin__nav">
        <template v-for="item in items" :key="item.to">
          <RouterLink
            v-if="item.enabled"
            :to="item.to"
            class="sora-admin__link"
            :class="{ 'sora-admin__link--active': item.active }"
            :aria-current="item.active ? 'page' : undefined"
          >
            <component :is="item.icon" class="sora-admin__icon" />
            {{ item.label }}
          </RouterLink>
          <span v-else class="sora-admin__link sora-admin__link--disabled" aria-disabled="true">
            <component :is="item.icon" class="sora-admin__icon" />
            {{ item.label }}
          </span>
        </template>
      </nav>
    </aside>

    <div class="sora-admin__main">
      <header class="sora-admin__topbar">
        <Button
          class="sora-admin__toggle"
          variant="outline"
          size="icon"
          aria-label="Mở menu"
          aria-controls="sora-admin-sidebar"
          :aria-expanded="open"
          @click="open = true"
        >
          <Menu />
        </Button>
        <h1 class="sora-admin__title">{{ title }}</h1>
        <span v-if="auth.user" class="sora-admin__user" data-testid="user-name">{{
          auth.user.name
        }}</span>
        <BranchSwitcher class="sora-admin__branch" />
        <ThemeToggle class="sora-admin__theme" />
        <LogoutButton />
      </header>
      <main class="sora-admin__content">
        <RouterView />
      </main>
    </div>
    <OwnItemNotifications />
  </div>
</template>

<style scoped lang="scss">
$bp: 768px;

.sora-admin {
  min-height: 100svh;
  background: var(--background);
  color: var(--foreground);

  &__overlay {
    position: fixed;
    inset: 0;
    z-index: 30;
    background: rgb(0 0 0 / 50%);
  }

  &__sidebar {
    position: fixed;
    inset: 0 auto 0 0;
    z-index: 40;
    display: flex;
    width: 16rem;
    max-width: 85vw;
    flex-direction: column;
    gap: 0.5rem;
    padding: 0.75rem;
    background: var(--card);
    border-right: 1px solid var(--border);
    transform: translateX(-100%);
    transition: transform 0.2s ease;

    &--open {
      transform: translateX(0);
    }
  }

  &__brand {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 3rem;
    padding: 0 0.5rem;
    font-weight: 600;
  }

  &__nav {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    overflow-y: auto;
  }

  &__link {
    display: flex;
    align-items: center;
    gap: 0.625rem;
    padding: 0.625rem 0.75rem;
    border-radius: var(--radius-md);
    font-size: 0.875rem;
    color: var(--foreground);
    text-decoration: none;

    &:hover {
      background: var(--accent);
    }

    &--active {
      background: var(--primary);
      color: var(--primary-foreground);

      &:hover {
        background: var(--primary);
      }
    }

    &--disabled {
      opacity: 0.45;
      cursor: not-allowed;

      &:hover {
        background: transparent;
      }
    }
  }

  &__icon {
    width: 1.125rem;
    height: 1.125rem;
    flex: none;
  }

  &__main {
    display: flex;
    min-width: 0;
    min-height: 100svh;
    flex-direction: column;
  }

  &__topbar {
    position: sticky;
    top: 0;
    z-index: 20;
    display: flex;
    align-items: center;
    gap: 0.75rem;
    height: 3.5rem;
    padding: 0 1rem;
    background: var(--background);
    border-bottom: 1px solid var(--border);
  }

  &__title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-size: 1rem;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  &__user {
    display: none;
    max-width: 12rem;
    overflow: hidden;
    font-size: 0.875rem;
    text-overflow: ellipsis;
    white-space: nowrap;

    @media (min-width: 640px) {
      display: inline;
    }
  }

  &__content {
    flex: 1;
    min-width: 0;
    padding: 1rem;
  }

  @media (min-width: $bp) {
    &__sidebar {
      transform: none;
      transition: none;
    }

    &__overlay,
    &__toggle,
    &__close {
      display: none;
    }

    &__main {
      margin-left: 16rem;
    }

    &__content {
      padding: 1.5rem;
    }
  }
}
</style>
