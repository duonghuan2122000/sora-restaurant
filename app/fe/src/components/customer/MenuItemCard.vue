<script setup lang="ts">
import { formatVnd } from '@/lib/format'
import { isOrderable, type MenuItem } from '@/lib/customerMenu'

withDefaults(defineProps<{ item: MenuItem; branchOpen?: boolean }>(), { branchOpen: true })
defineEmits<{ select: [item: MenuItem] }>()
</script>

<template>
  <article
    class="sora-menu-card"
    :class="{ 'sora-menu-card--sold-out': item.sold_out || item.available_now === false }"
    :aria-disabled="!isOrderable(item, branchOpen)"
    @click="isOrderable(item, branchOpen) && $emit('select', item)"
  >
    <div class="sora-menu-card__body">
      <h3 class="sora-menu-card__title">{{ item.name }}</h3>
      <p v-if="item.description" class="sora-menu-card__desc">{{ item.description }}</p>
      <div v-if="item.labels?.length || item.sold_out || item.available_now === false" class="sora-menu-card__labels">
        <span v-for="l in item.labels" :key="l" class="sora-menu-card__label">{{ l }}</span>
        <span v-if="item.sold_out" class="sora-menu-card__label sora-menu-card__label--out">
          Tạm hết
        </span>
        <span
          v-else-if="item.available_now === false"
          class="sora-menu-card__label sora-menu-card__label--out"
          data-test="sale-from"
        >
          {{ item.sale_from ? `Bán từ ${item.sale_from}` : 'Ngoài khung giờ bán' }}
        </span>
      </div>
      <p class="sora-menu-card__price">
        {{ formatVnd(item.price) }}
        <s v-if="item.compare_price" class="sora-menu-card__compare">
          {{ formatVnd(item.compare_price) }}
        </s>
      </p>
    </div>
    <img
      v-if="item.image_url"
      class="sora-menu-card__img"
      :src="item.image_url"
      :alt="item.name"
      loading="lazy"
      decoding="async"
    />
  </article>
</template>

<style scoped lang="scss">
.sora-menu-card {
  display: flex;
  gap: 12px;
  padding: 14px 0;

  &--sold-out {
    opacity: 0.5;
  }

  &__body {
    flex: 1;
    min-width: 0;
  }

  &__title {
    font-weight: 600;
  }

  &__desc {
    margin-top: 2px;
    font-size: 13px;
    color: var(--muted-foreground);
  }

  &__labels {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 4px;
  }

  &__label {
    padding: 1px 6px;
    border-radius: 999px;
    font-size: 11px;
    background: var(--muted);

    &--out {
      background: var(--destructive);
      color: #fff;
    }
  }

  &__price {
    margin-top: 4px;
    font-weight: 600;
  }

  &__compare {
    margin-left: 6px;
    font-weight: 400;
    font-size: 12px;
    color: var(--muted-foreground);
  }

  &__img {
    width: 88px;
    height: 88px;
    flex: none;
    border-radius: 8px;
    object-fit: cover;
  }
}
</style>
