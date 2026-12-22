<script setup lang="ts">
import { Button } from '@/components/ui/button'
import { useAlertSound } from '@/composables/useAlertSound'

const { enabled, enable, disable } = useAlertSound()
</script>

<template>
  <Button
    variant="outline"
    size="sm"
    data-testid="sound-toggle"
    :aria-pressed="enabled"
    @click="enabled ? disable() : enable()"
  >
    {{ enabled ? 'Tắt âm thanh' : 'Bật âm thanh' }}
  </Button>
</template>
