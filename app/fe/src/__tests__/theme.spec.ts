import { beforeEach, describe, expect, it } from 'vitest'
import { THEME_KEY, parseMode, readStoredMode, resolveTheme, useTheme } from '@/lib/theme'

describe('theme', () => {
  beforeEach(() => {
    localStorage.clear()
    document.documentElement.classList.remove('dark')
  })

  it('parseMode: giá trị lạ -> system', () => {
    expect(parseMode('dark')).toBe('dark')
    expect(parseMode('light')).toBe('light')
    expect(parseMode('xyz')).toBe('system')
    expect(parseMode(null)).toBe('system')
  })

  it('resolveTheme theo hệ thống khi chọn system', () => {
    expect(resolveTheme('system', true)).toBe('dark')
    expect(resolveTheme('system', false)).toBe('light')
    expect(resolveTheme('light', true)).toBe('light')
    expect(resolveTheme('dark', false)).toBe('dark')
  })

  it('setMode lưu lại và đặt class dark', () => {
    const { setMode } = useTheme()
    setMode('dark')
    expect(localStorage.getItem(THEME_KEY)).toBe('dark')
    expect(document.documentElement.classList.contains('dark')).toBe(true)
    expect(readStoredMode()).toBe('dark')
    setMode('light')
    expect(document.documentElement.classList.contains('dark')).toBe(false)
  })

  it('chọn system xóa giá trị đã lưu', () => {
    const { setMode } = useTheme()
    setMode('dark')
    setMode('system')
    expect(localStorage.getItem(THEME_KEY)).toBeNull()
    expect(readStoredMode()).toBe('system')
  })
})
