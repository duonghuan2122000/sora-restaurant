<script setup lang="ts">
import { Clock, UtensilsCrossed } from 'lucide-vue-next'
import type { MenuHeader } from '@/lib/customerMenu'

defineProps<{ header: MenuHeader }>()
</script>

<template>
  <section class="sora-menu-header">
    <div class="sora-menu-header__top">
      <img
        v-if="header.brand.logo_url"
        class="sora-menu-header__logo"
        :src="header.brand.logo_url"
        :alt="header.brand.name"
      />
      <span v-else class="sora-menu-header__logo sora-menu-header__logo--fallback" aria-hidden="true">
        <UtensilsCrossed :size="20" />
      </span>
      <div class="sora-menu-header__info">
        <h1 class="sora-menu-header__branch">{{ header.branch.name }}</h1>
        <p v-if="header.table.name" class="sora-menu-header__table">Bàn {{ header.table.name }}</p>
      </div>
    </div>
    <p class="sora-menu-header__hours" :class="{ 'sora-menu-header__hours--closed': !header.open }">
      <Clock :size="14" aria-hidden="true" />
      <template v-if="!header.open">
        Hiện ngoài giờ mở cửa<template v-if="header.next_open_text"> · {{ header.next_open_text }}</template>
      </template>
      <template v-else>{{
        header.hours_text ? `Giờ mở cửa hôm nay ${header.hours_text}` : 'Mở cả ngày'
      }}</template>
    </p>
    <p v-if="header.notice" class="sora-menu-header__notice" role="note">{{ header.notice }}</p>
  </section>
</template>

<style scoped lang="scss">
.sora-menu-header {
  padding: 14px 0 10px;

  &__top {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  &__logo {
    flex: none;
    width: 44px;
    height: 44px;
    border-radius: 12px;
    object-fit: cover;

    &--fallback {
      display: grid;
      place-items: center;
      background: var(--primary);
      color: var(--primary-foreground);
    }
  }

  &__info {
    min-width: 0;
  }

  &__branch {
    overflow: hidden;
    font-size: 18px;
    font-weight: 600;
    line-height: 1.25;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  &__table {
    color: var(--muted-foreground);
    font-size: 13px;
  }

  &__hours {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 10px;
    color: var(--muted-foreground);
    font-size: 13px;

    &--closed {
      color: var(--destructive);
    }
  }

  &__notice {
    margin-top: 8px;
    padding: 8px 10px;
    border-radius: 8px;
    background: var(--muted);
    font-size: 13px;
  }
}
</style>
