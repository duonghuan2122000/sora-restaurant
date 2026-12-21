import { ref } from 'vue'

// RT-09: trình duyệt chặn tự phát âm thanh, nên cần một cú bấm của người dùng để tạo AudioContext.
// Trạng thái dùng chung toàn app (module-level) để nút bật ở màn nào cũng áp dụng cho cả hai màn.
const enabled = ref(false)
let ctx: AudioContext | null = null

function enable() {
  const Ctor = window.AudioContext
  if (!Ctor) return
  ctx ??= new Ctor()
  void ctx.resume()
  enabled.value = true
  beep()
}

function disable() {
  enabled.value = false
}

function beep() {
  if (!enabled.value || !ctx) return
  try {
    const osc = ctx.createOscillator()
    const gain = ctx.createGain()
    osc.frequency.value = 880
    gain.gain.value = 0.2
    osc.connect(gain)
    gain.connect(ctx.destination)
    osc.start()
    osc.stop(ctx.currentTime + 0.25)
  } catch {
    // Không phát được thì bỏ qua, không ảnh hưởng nghiệp vụ.
  }
}

/** Kêu khi có id mới so với danh sách trước (bỏ qua lần tải đầu: `prev` là null). */
function beepIfNew(prev: number[] | null, next: number[]) {
  if (prev !== null && next.some((id) => !prev.includes(id))) beep()
}

export function useAlertSound() {
  return { enabled, enable, disable, beep, beepIfNew }
}
