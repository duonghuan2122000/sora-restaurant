// P-08: nghe kênh cá nhân `user.{id}` — thông báo món chờ duyệt / kết quả duyệt.
import { onBeforeUnmount, watch, type Ref } from 'vue'
import { useEcho } from '@/composables/useEcho'

export interface OwnItemPending {
  item_id: number
  item_name: string
  branch_id: number
}

export interface OwnItemDecided {
  item_id: number
  item_name: string
  status: 'approved' | 'rejected'
  reject_reason: string | null
}

/** Gọi trong setup(); đổi `userId` (đăng nhập/đăng xuất) thì đổi kênh theo. */
export function useUserChannel(
  userId: Readonly<Ref<number | null>>,
  onPending: (event: OwnItemPending) => void,
  onDecided: (event: OwnItemDecided) => void,
) {
  const { echo } = useEcho()
  let name: string | null = null

  function leave() {
    if (name) echo.leaveChannel(name)
    name = null
  }

  watch(
    userId,
    (id) => {
      leave()
      if (id === null) return
      const channel = echo.private(`user.${id}`)
      channel.listen('.own-item.pending', onPending)
      channel.listen('.own-item.decided', onDecided)
      name = channel.name
    },
    { immediate: true },
  )
  onBeforeUnmount(leave)
}
