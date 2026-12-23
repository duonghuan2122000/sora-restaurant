// Echo giả cho test: ghi lại listener theo kênh để bắn sự kiện.
export const channels = new Map<string, Map<string, () => void>>()

export function emit(channel: string, event: string) {
  channels.get(channel)?.get(event)?.()
}

export const createEcho = () => ({
  disconnect: () => {},
  leaveChannel: (name: string) => void channels.delete(name),
  private(name: string) {
    const listeners = new Map<string, () => void>()
    channels.set(name, listeners)
    return { name, listen: (event: string, cb: () => void) => listeners.set(event, cb) }
  },
  connector: { pusher: { connection: { state: 'connected', bind: () => {} } } },
})
