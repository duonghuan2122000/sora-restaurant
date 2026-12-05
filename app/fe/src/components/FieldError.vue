<script setup lang="ts">
// Hiện thông báo lỗi theo trường ngay dưới ô nhập.
defineProps<{ errors?: string[] }>()
</script>

<template>
  <div v-if="errors && errors.length > 0" class="sora-field-error" role="alert">
    <p v-for="(text, index) in errors" :key="index" class="sora-field-error__item">{{ text }}</p>
  </div>
</template>

<style scoped lang="scss">
.sora-field-error {
  margin-top: 0.25rem;
  color: var(--destructive, #dc2626);
  font-size: 0.875rem;

  &__item {
    margin: 0;
  }
}
</style>
