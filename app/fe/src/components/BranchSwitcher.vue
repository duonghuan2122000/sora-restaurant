<script setup lang="ts">
import { computed } from 'vue'
import { Building2 } from 'lucide-vue-next'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const canSwitch = computed(() => auth.branches.length > 1)

function onChange(e: Event) {
  auth.selectBranch(Number((e.target as HTMLSelectElement).value))
}
</script>

<template>
  <div v-if="auth.currentBranch" class="sora-branch-switcher">
    <Building2 class="sora-branch-switcher__icon" aria-hidden="true" />
    <select
      v-if="canSwitch"
      class="sora-branch-switcher__select"
      aria-label="Chi nhánh làm việc"
      data-testid="branch-select"
      :value="auth.currentBranch.id"
      @change="onChange"
    >
      <option v-for="b in auth.branches" :key="b.id" :value="b.id">{{ b.name }}</option>
    </select>
    <span v-else class="sora-branch-switcher__name" data-testid="branch-name">{{
      auth.currentBranch.name
    }}</span>
  </div>
</template>

<style scoped lang="scss">
.sora-branch-switcher {
  display: flex;
  align-items: center;
  gap: 0.375rem;
  min-width: 0;
  max-width: 11rem;
  font-size: 0.875rem;

  @media (min-width: 640px) {
    max-width: 16rem;
  }

  &__icon {
    flex: none;
    width: 1rem;
    height: 1rem;
  }

  &__select {
    min-width: 0;
    max-width: 100%;
    padding: 0.25rem 0.375rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--background);
    color: var(--foreground);
    text-overflow: ellipsis;
  }

  &__name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
}
</style>
