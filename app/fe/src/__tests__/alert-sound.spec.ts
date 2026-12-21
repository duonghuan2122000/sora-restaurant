import { beforeEach, describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import AlertSoundToggle from '@/components/AlertSoundToggle.vue'
import { useAlertSound } from '@/composables/useAlertSound'

const start = vi.fn<() => void>()

class FakeAudioContext {
  currentTime = 0
  destination = {}
  resume = vi.fn<() => Promise<void>>(() => Promise.resolve())
  createGain = () => ({ gain: { value: 0 }, connect: () => {} })
  createOscillator = () => ({ frequency: { value: 0 }, connect: () => {}, start, stop: () => {} })
}

describe('useAlertSound (RT-09)', () => {
  beforeEach(() => {
    start.mockClear()
    vi.stubGlobal('AudioContext', FakeAudioContext)
    useAlertSound().disable()
  })

  it('chưa bật thì không kêu', () => {
    useAlertSound().beepIfNew([1], [1, 2])
    expect(start).not.toHaveBeenCalled()
  })

  it('bật bằng nút, kêu khi có id mới; không kêu lần tải đầu hoặc khi không có id mới', async () => {
    const w = mount(AlertSoundToggle)
    await w.get('[data-testid="sound-toggle"]').trigger('click')
    expect(w.text()).toContain('Tắt âm thanh')
    start.mockClear()
    const { beepIfNew } = useAlertSound()
    beepIfNew(null, [1])
    beepIfNew([1, 2], [2])
    expect(start).not.toHaveBeenCalled()
    beepIfNew([1], [1, 2])
    expect(start).toHaveBeenCalledTimes(1)
  })
})
