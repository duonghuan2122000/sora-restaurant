// RT-11: nghe một sự kiện trên kênh `branch.{id}.service`; đổi chi nhánh thì đổi kênh, nối lại thì tải lại (BR-12).
import { onBeforeUnmount, watch, type Ref } from 'vue'
import { useEcho } from '@/composables/useEcho'
import { useResyncOnReconnect } from '@/composables/useResyncOnReconnect'

/** Gọi trong setup(); `event` là tên broadcastAs có dấu "." đầu. */
export function useServiceChannel(branchId: Readonly<Ref<number | null>>, event: string, reload: () => void) {
  const { echo } = useEcho()
  let name: string | null = null

  function leave() {
    if (name) echo.leaveChannel(name)
    name = null
  }

  watch(
    branchId,
    (id) => {
      leave()
      if (id === null) return
      const channel = echo.private(`branch.${id}.service`)
      channel.listen(event, reload)
      name = channel.name
    },
    { immediate: true },
  )
  useResyncOnReconnect(reload)
  onBeforeUnmount(leave)
}
