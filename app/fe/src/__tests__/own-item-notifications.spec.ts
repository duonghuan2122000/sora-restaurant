import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import OwnItemNotifications from '@/components/admin/OwnItemNotifications.vue'
import { useAuthStore, type AuthRole } from '@/stores/auth'

// Echo giả: ghi lại listener theo kênh `user.{id}`, cho test bắn sự kiện.
const echoMock = vi.hoisted(() => {
  type Listener = (payload?: unknown) => void
  const channels = new Map<string, Map<string, Listener>>()
  const leaveChannel = vi.fn<(name: string) => void>((name) => void channels.delete(name))
  const createEcho = vi.fn<() => unknown>(() => ({
    disconnect: () => {},
    leaveChannel,
    private: (name: string) => ({
      name,
      listen(event: string, cb: Listener) {
        const listeners = channels.get(name) ?? new Map<string, Listener>()
        listeners.set(event, cb)
        channels.set(name, listeners)
        return this
      },
    }),
    connector: { pusher: { connection: { state: 'connected', bind: () => {} } } },
  }))
  return { channels, leaveChannel, createEcho }
})

vi.mock('@/lib/echo', () => ({ createEcho: echoMock.createEcho }))

function emit(channel: string, event: string, payload: unknown) {
  echoMock.channels.get(channel)?.get(event)?.(payload)
}

const wrappers: VueWrapper[] = []

function mountComponent(role: AuthRole = 'owner', id = 7) {
  setActivePinia(createPinia())
  const auth = useAuthStore()
  auth.user = { id, name: 'Người thử', email: null, phone: null, role, branches: [] }
  const w = mount(OwnItemNotifications)
  wrappers.push(w)
  return w
}

afterEach(() => wrappers.splice(0).forEach((w) => w.unmount()))
beforeEach(() => {
  echoMock.channels.clear()
  echoMock.leaveChannel.mockClear()
})

describe('OwnItemNotifications (P-08)', () => {
  it('hiện thông báo khi có món chờ duyệt trên kênh user.{id}', async () => {
    const w = mountComponent('owner', 7)
    emit('user.7', '.own-item.pending', { item_id: 1, item_name: 'Bún cá', branch_id: 2 })
    await w.vm.$nextTick()
    expect(w.text()).toContain('Món "Bún cá" đang chờ bạn duyệt.')
  })

  it('hiện kết quả duyệt (từ chối kèm lý do)', async () => {
    const w = mountComponent('manager', 9)
    emit('user.9', '.own-item.decided', {
      item_id: 1,
      item_name: 'Chè khúc bạch',
      status: 'rejected',
      reject_reason: 'Thiếu ảnh món',
    })
    await w.vm.$nextTick()
    expect(w.text()).toContain('Món "Chè khúc bạch" bị từ chối: Thiếu ảnh món')
  })

  it('hiện kết quả duyệt (đã duyệt) và đóng được bằng nút ×', async () => {
    const w = mountComponent('manager', 9)
    emit('user.9', '.own-item.decided', {
      item_id: 2,
      item_name: 'Gỏi cuốn',
      status: 'approved',
      reject_reason: null,
    })
    await w.vm.$nextTick()
    expect(w.text()).toContain('Món "Gỏi cuốn" đã được duyệt.')
    await w.find('.sora-own-item-toasts__close').trigger('click')
    expect(w.text()).not.toContain('Gỏi cuốn')
  })

  it('rời kênh cũ khi người dùng đổi (đăng xuất)', () => {
    const w = mountComponent('owner', 7)
    expect(echoMock.channels.has('user.7')).toBe(true)
    w.unmount()
    expect(echoMock.leaveChannel).toHaveBeenCalledWith('user.7')
  })
})
