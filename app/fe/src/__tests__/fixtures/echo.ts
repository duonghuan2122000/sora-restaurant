// Echo giả cho test: ghi lại listener theo kênh để bắn sự kiện.
export const channels = new Map<string, Map<string, (payload?: unknown) => void>>()

export function emit(channel: string, event: string, payload?: unknown) {
  channels.get(channel)?.get(event)?.(payload)
}

export const createEcho = () => ({
  disconnect: () => {},
  leaveChannel: (name: string) => void channels.delete(name),
  private(name: string) {
    const listeners = new Map<string, (payload?: unknown) => void>()
    channels.set(name, listeners)
    return { name, listen: (event: string, cb: (payload?: unknown) => void) => listeners.set(event, cb) }
  },
  connector: { pusher: { connection: { state: 'connected', bind: () => {} } } },
})
