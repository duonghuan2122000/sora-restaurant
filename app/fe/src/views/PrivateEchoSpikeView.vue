<script setup lang="ts">
// Spike N-05: kiểm chứng ủy quyền kênh private qua POST /broadcasting/auth (cookie session + CSRF).
import { onMounted, onUnmounted, ref } from 'vue'
import type Echo from 'laravel-echo'
import { createEcho } from '../lib/echo'

type ChannelState = 'pending' | 'allowed' | 'denied'

interface SpikeEvent {
  event: string
  message: string
  receivedAt: string
}

const ALLOWED_CHANNEL = 'spike.private'
const DENIED_CHANNEL = 'spike.denied'
const MAX_EVENTS = 20

const allowedState = ref<ChannelState>('pending')
const deniedState = ref<ChannelState>('pending')
const events = ref<SpikeEvent[]>([])

let echo: Echo<'reverb'> | null = null

function watch(name: string, state: typeof allowedState) {
  const channel = echo!.private(name)
  channel.subscribed(() => (state.value = 'allowed'))
  channel.error(() => (state.value = 'denied'))
  return channel
}

onMounted(() => {
  echo = createEcho()
  // Dấu "." ở đầu: backend phát tên event trần, không có namespace (xem N-04).
  watch(ALLOWED_CHANNEL, allowedState).listen(
    '.BroadcastSpikePrivate',
    (payload: { message: string }) => {
      events.value = [
        {
          event: 'BroadcastSpikePrivate',
          message: payload?.message ?? '',
          receivedAt: new Date().toLocaleTimeString('vi-VN'),
        },
        ...events.value,
      ].slice(0, MAX_EVENTS)
    },
  )
  watch(DENIED_CHANNEL, deniedState)
})

onUnmounted(() => {
  if (!echo) return
  echo.leaveChannel(`private-${ALLOWED_CHANNEL}`)
  echo.leaveChannel(`private-${DENIED_CHANNEL}`)
  echo.disconnect()
  echo = null
})

const label: Record<ChannelState, string> = {
  pending: 'Đang xin quyền...',
  allowed: 'Được phép',
  denied: 'Bị từ chối',
}
</script>

<template>
  <main class="mx-auto flex max-w-xl flex-col gap-4 p-6">
    <h1 class="text-xl font-semibold">Spike N-05 — Ủy quyền kênh private</h1>
    <p class="text-sm text-gray-500">
      Đăng nhập ở /spike/auth trước; chưa đăng nhập thì cả hai kênh bị từ chối.
    </p>

    <p data-testid="allowed-status">
      <code>private-{{ ALLOWED_CHANNEL }}</code
      >: <strong>{{ label[allowedState] }}</strong>
    </p>
    <p data-testid="denied-status">
      <code>private-{{ DENIED_CHANNEL }}</code> (luôn từ chối):
      <strong>{{ label[deniedState] }}</strong>
    </p>

    <p v-if="events.length === 0" data-testid="empty" class="text-gray-500">
      Chưa nhận sự kiện nào. Phát: <code>POST /api/realtime/spike/private</code>.
    </p>
    <ul v-else data-testid="event-list">
      <li v-for="(item, index) in events" :key="`${item.receivedAt}-${index}`">
        {{ item.event }} — {{ item.message }} ({{ item.receivedAt }})
      </li>
    </ul>
  </main>
</template>
