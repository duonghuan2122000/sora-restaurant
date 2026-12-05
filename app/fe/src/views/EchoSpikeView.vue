<script setup lang="ts">
// Spike N-04: kiểm chứng Laravel Echo trên Vue nhận sự kiện từ Reverb (dựng ở N-03).
import { onMounted, onUnmounted, ref } from 'vue'
import type Echo from 'laravel-echo'
import { createEcho } from '../lib/echo'

type ConnectionStatus = 'connecting' | 'connected' | 'error'

interface SpikeEvent {
  event: string
  message: string
  receivedAt: string
}

const CHANNEL = 'spike.reverb'
const MAX_EVENTS = 20

const status = ref<ConnectionStatus>('connecting')
const events = ref<SpikeEvent[]>([])

let echo: Echo<'reverb'> | null = null

function addEvent(eventName: string, payload: { message?: string }) {
  events.value = [
    {
      event: eventName,
      message: payload?.message ?? '',
      receivedAt: new Date().toLocaleTimeString('vi-VN'),
    },
    ...events.value,
  ].slice(0, MAX_EVENTS)
}

onMounted(() => {
  echo = createEcho()

  const pusherConnection = echo.connector.pusher.connection
  pusherConnection.bind('connected', () => (status.value = 'connected'))
  pusherConnection.bind('error', () => (status.value = 'error'))
  pusherConnection.bind('unavailable', () => (status.value = 'error'))
  pusherConnection.bind('failed', () => (status.value = 'error'))

  // Dấu "." ở đầu bắt buộc: Echo mặc định thêm tiền tố namespace (kiểu Laravel PHP "App.Events."),
  // nhưng backend laravel-rust phát tên event trần (`BroadcastSpikeQueued`), không có namespace đó.
  echo
    .channel(CHANNEL)
    .listen('.BroadcastSpikeQueued', (payload: { message: string }) =>
      addEvent('BroadcastSpikeQueued', payload),
    )
    .listen('.BroadcastSpikeImmediate', (payload: { message: string }) =>
      addEvent('BroadcastSpikeImmediate', payload),
    )
})

onUnmounted(() => {
  if (!echo) return
  echo.leaveChannel(CHANNEL)
  echo.disconnect()
  echo = null
})
</script>

<template>
  <main class="sora-echo-spike">
    <h1 class="sora-echo-spike__title">Spike N-04 — Echo trên Vue nhận sự kiện</h1>

    <p
      class="sora-echo-spike__status"
      :class="`sora-echo-spike__status--${status}`"
      data-testid="status"
    >
      <template v-if="status === 'connecting'">Đang kết nối...</template>
      <template v-else-if="status === 'connected'">Đã kết nối tới Reverb</template>
      <template v-else>Lỗi kết nối tới Reverb</template>
    </p>

    <p v-if="events.length === 0" class="sora-echo-spike__empty" data-testid="empty">
      Chưa nhận được sự kiện nào. Phát một sự kiện thử từ backend (N-03) để xem tại đây.
    </p>

    <ul v-else class="sora-echo-spike__event-list" data-testid="event-list">
      <li
        v-for="(item, index) in events"
        :key="`${item.receivedAt}-${index}`"
        class="sora-echo-spike__event-item"
      >
        <span class="sora-echo-spike__event-item-name">{{ item.event }}</span>
        <span class="sora-echo-spike__event-item-message">{{ item.message }}</span>
        <span class="sora-echo-spike__event-item-time">{{ item.receivedAt }}</span>
      </li>
    </ul>
  </main>
</template>

<style scoped lang="scss">
.sora-echo-spike {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  max-width: 640px;
  margin: 0 auto;
  padding: 1.5rem;

  &__title {
    font-size: 1.25rem;
    font-weight: 600;
  }

  &__status {
    padding: 0.5rem 0.75rem;
    border-radius: 0.375rem;
    font-weight: 500;

    &--connecting {
      background: #fef3c7;
      color: #92400e;
    }

    &--connected {
      background: #dcfce7;
      color: #166534;
    }

    &--error {
      background: #fee2e2;
      color: #991b1b;
    }
  }

  &__empty {
    color: #6b7280;
  }

  &__event-list {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    list-style: none;
    padding: 0;
    margin: 0;
  }

  &__event-item {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: baseline;
    padding: 0.5rem 0.75rem;
    border: 1px solid #e5e7eb;
    border-radius: 0.375rem;

    &-name {
      font-weight: 600;
    }

    &-message {
      flex: 1;
    }

    &-time {
      color: #6b7280;
      font-size: 0.875rem;
    }
  }
}
</style>
