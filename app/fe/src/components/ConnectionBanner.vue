<script setup lang="ts">
import { useEchoState } from '@/composables/useEcho'

const state = useEchoState()
</script>

<template>
  <p v-if="state === 'offline'" class="sora-connection-banner" role="alert">
    Mất kết nối — đang tự nối lại...
  </p>
</template>

<style scoped lang="scss">
.sora-connection-banner {
  padding: 0.5rem 1rem;
  text-align: center;
  font-size: 0.875rem;
  color: #fff;
  background: #b45309;
}
</style>
