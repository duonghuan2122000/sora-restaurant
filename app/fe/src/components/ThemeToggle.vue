<script setup lang="ts">
import { computed } from 'vue'
import { Monitor, Moon, Sun } from 'lucide-vue-next'
import { Button } from '@/components/ui/button'
import { useTheme, type ThemeMode } from '@/lib/theme'

withDefaults(defineProps<{ compact?: boolean }>(), { compact: false })

const { mode, setMode } = useTheme()
const options: { value: ThemeMode; label: string }[] = [
  { value: 'light', label: 'Sáng' },
  { value: 'dark', label: 'Tối' },
  { value: 'system', label: 'Theo hệ thống' },
]

const current = computed(() => options.find((o) => o.value === mode.value) ?? options[2]!)
const icon = computed(() => ({ light: Sun, dark: Moon, system: Monitor })[mode.value])

/** Chế độ gọn: bấm để chuyển vòng sáng → tối → theo hệ thống. */
function cycle() {
  const i = options.findIndex((o) => o.value === mode.value)
  setMode(options[(i + 1) % options.length]!.value)
}
</script>

<template>
  <Button
    v-if="compact"
    class="sora-theme-toggle sora-theme-toggle--compact"
    size="icon"
    variant="ghost"
    :aria-label="`Giao diện: ${current.label}. Bấm để đổi`"
    :title="current.label"
    @click="cycle"
  >
    <component :is="icon" :size="18" />
  </Button>
  <div
    v-else
    class="sora-theme-toggle flex flex-wrap gap-2"
    role="group"
    aria-label="Chế độ giao diện"
  >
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
