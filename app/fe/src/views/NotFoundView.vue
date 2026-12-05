<script setup lang="ts">
import { RouterLink } from 'vue-router'
</script>

<template>
  <main class="mx-auto flex min-h-svh max-w-md flex-col justify-center gap-2 p-6">
    <h1 class="text-xl font-semibold">Không tìm thấy trang</h1>
    <RouterLink to="/" class="text-sm underline">Về trang chủ</RouterLink>
  </main>
</template>
