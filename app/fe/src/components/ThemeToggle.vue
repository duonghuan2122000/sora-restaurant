<script setup lang="ts">
import { Button } from '@/components/ui/button'
import { useTheme, type ThemeMode } from '@/lib/theme'

const { mode, setMode } = useTheme()
const options: { value: ThemeMode; label: string }[] = [
  { value: 'light', label: 'Sáng' },
  { value: 'dark', label: 'Tối' },
  { value: 'system', label: 'Theo hệ thống' },
]
</script>

<template>
  <div class="sora-theme-toggle flex flex-wrap gap-2" role="group" aria-label="Chế độ giao diện">
    <Button
      v-for="o in options"
      :key="o.value"
      size="sm"
      :variant="mode === o.value ? 'default' : 'outline'"
      :aria-pressed="mode === o.value"
      @click="setMode(o.value)"
    >
      {{ o.label }}
    </Button>
  </div>
</template>
