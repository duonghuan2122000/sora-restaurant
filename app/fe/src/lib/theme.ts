import { ref } from 'vue'

export type ThemeMode = 'light' | 'dark' | 'system'

export const THEME_KEY = 'sora-theme'

export function parseMode(value: string | null | undefined): ThemeMode {
  return value === 'light' || value === 'dark' ? value : 'system'
}

export function resolveTheme(mode: ThemeMode, systemDark: boolean): 'light' | 'dark' {
  if (mode === 'system') return systemDark ? 'dark' : 'light'
  return mode
}

function systemQuery(): MediaQueryList | null {
  return typeof window !== 'undefined' && typeof window.matchMedia === 'function'
    ? window.matchMedia('(prefers-color-scheme: dark)')
    : null
}

export function readStoredMode(): ThemeMode {
  try {
    return parseMode(localStorage.getItem(THEME_KEY))
  } catch {
    return 'system'
  }
}

export function applyTheme(mode: ThemeMode): void {
  const dark = resolveTheme(mode, systemQuery()?.matches ?? false) === 'dark'
  document.documentElement.classList.toggle('dark', dark)
}

const mode = ref<ThemeMode>('system')

/** Gọi một lần ở main.ts: áp dụng giao diện đã lưu và theo dõi đổi chế độ hệ thống. */
export function initTheme(): void {
  mode.value = readStoredMode()
  applyTheme(mode.value)
  systemQuery()?.addEventListener('change', () => {
    if (mode.value === 'system') applyTheme('system')
  })
}

export function useTheme() {
  function setMode(next: ThemeMode) {
    mode.value = next
    try {
      if (next === 'system') localStorage.removeItem(THEME_KEY)
      else localStorage.setItem(THEME_KEY, next)
    } catch {
      // bỏ qua: không ghi nhớ được nhưng vẫn áp dụng
    }
    applyTheme(next)
  }
  return { mode, setMode }
}
