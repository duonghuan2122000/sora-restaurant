// Composable Echo dùng chung (RT-03): một kết nối cho cả app, phản ánh trạng thái để hiện "Mất kết nối" (BR-12).
import { onUnmounted, readonly, ref } from 'vue'
import type Echo from 'laravel-echo'
import { createEcho } from '@/lib/echo'

export type EchoState = 'connecting' | 'connected' | 'offline'

const state = ref<EchoState>('connecting')
let echo: Echo<'reverb'> | null = null
let refs = 0

/** Ánh xạ trạng thái pusher-js; việc tự nối lại do pusher-js đảm nhiệm. */
export function mapState(pusherState: string): EchoState {
  if (pusherState === 'connected') return 'connected'
  if (pusherState === 'initialized' || pusherState === 'connecting') return 'connecting'
  return 'offline'
}

function acquire() {
  if (!echo) {
    echo = createEcho()
    const connection = echo.connector.pusher.connection
    state.value = mapState(connection.state)
    connection.bind('state_change', (s: { current: string }) => {
      state.value = mapState(s.current)
    })
  }
  refs++
  return echo
}

function release() {
  if (--refs > 0 || !echo) return
  echo.disconnect()
  echo = null
  state.value = 'connecting'
}

/** Gọi trong setup(); kết nối đóng khi component cuối cùng rời trang. */
export function useEcho() {
  const instance = acquire()
  onUnmounted(release)
  return { echo: instance, state: readonly(state) }
}

export function useEchoState() {
  return readonly(state)
}
