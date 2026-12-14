import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { moveAt, useDragSort } from '@/lib/dragSort'
import { reorderCategories } from '@/lib/categories'
import { reorderMenuItems } from '@/lib/menuItems'
import * as api from '@/lib/api'

vi.mock('@/lib/api', async (orig) => {
  const actual = await orig<typeof import('@/lib/api')>()
  return { ...actual, web: vi.fn<typeof actual.web>().mockResolvedValue([]) }
})

describe('moveAt', () => {
  it('dời phần tử, không đổi mảng gốc', () => {
    const a = [1, 2, 3]
    expect(moveAt(a, 0, 2)).toEqual([2, 3, 1])
    expect(a).toEqual([1, 2, 3])
  })
  it('chỉ số ngoài biên → giữ nguyên', () => {
    expect(moveAt([1, 2], 0, 5)).toEqual([1, 2])
  })
})

describe('useDragSort', () => {
  it('phím mũi tên xuống đổi chỗ và gọi commit', () => {
    const rows = ref([{ id: 1 }, { id: 2 }])
    const commit = vi.fn<(next: { id: number }[], previous: { id: number }[]) => void>()
    const { onKey } = useDragSort(rows, commit)
    onKey(new KeyboardEvent('keydown', { key: 'ArrowDown' }), 1)
    expect(rows.value.map((r) => r.id)).toEqual([2, 1])
    expect(commit).toHaveBeenCalledWith(rows.value, [{ id: 1 }, { id: 2 }])
  })
  it('hàng cuối bấm xuống → không làm gì', () => {
    const rows = ref([{ id: 1 }, { id: 2 }])
    const commit = vi.fn<(next: { id: number }[], previous: { id: number }[]) => void>()
    useDragSort(rows, commit).onKey(new KeyboardEvent('keydown', { key: 'ArrowDown' }), 2)
    expect(commit).not.toHaveBeenCalled()
  })
})

describe('API sắp thứ tự', () => {
  it('gửi đúng body', async () => {
    await reorderCategories([2, 1])
    expect(api.web).toHaveBeenCalledWith('/menu/categories/reorder', { method: 'POST', body: '{"ids":[2,1]}' })
    await reorderMenuItems(3, [5, 4])
    expect(api.web).toHaveBeenCalledWith('/menu/items/reorder', {
      method: 'POST',
      body: '{"category_id":3,"ids":[5,4]}',
    })
  })
})
