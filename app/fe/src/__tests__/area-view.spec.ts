import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import AreaListView from '@/views/admin/AreaListView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/areas'
import { useAuthStore, type AuthBranch } from '@/stores/auth'

vi.mock('@/lib/areas', async (orig) => {
  const actual = await orig<typeof import('@/lib/areas')>()
  return {
    ...actual,
    fetchAreas: vi.fn<typeof actual.fetchAreas>(),
    reorderAreas: vi.fn<typeof actual.reorderAreas>(),
    deleteArea: vi.fn<typeof actual.deleteArea>(),
  }
})
const fetchMock = vi.mocked(lib.fetchAreas)
const reorderMock = vi.mocked(lib.reorderAreas)
const deleteMock = vi.mocked(lib.deleteArea)

const branch: AuthBranch = { id: 2, code: 'sora-q1', name: 'Sora Q1', station: null }

async function mountWithBranch(branches: AuthBranch[] = [branch]) {
  setActivePinia(createPinia())
  useAuthStore().user = { id: 1, name: 'U', email: null, phone: null, role: 'manager', branches }
  const w = mount(AreaListView)
  await flushPromises()
  return w
}

describe('AreaListView', () => {
  beforeEach(() => {
    fetchMock.mockReset()
    reorderMock.mockReset()
    deleteMock.mockReset()
    fetchMock.mockResolvedValue([
      { id: 1, name: 'Tầng 1', sort: 1 },
      { id: 2, name: 'Sân vườn', sort: 2 },
    ])
  })

  it('chưa chọn chi nhánh → báo và không gọi API', async () => {
    const w = await mountWithBranch([])
    expect(w.find('[data-testid=no-branch]').exists()).toBe(true)
    expect(fetchMock).not.toHaveBeenCalled()
  })

  it('hiện danh sách khu vực theo chi nhánh đang chọn', async () => {
    const w = await mountWithBranch()
    expect(fetchMock).toHaveBeenCalledWith(2)
    const rows = w.findAll('[data-testid=area-row]')
    expect(rows).toHaveLength(2)
    expect(rows[0]!.text()).toContain('Tầng 1')
    expect(rows[1]!.text()).toContain('Sân vườn')
  })

  it('danh sách rỗng', async () => {
    fetchMock.mockResolvedValue([])
    const w = await mountWithBranch()
    expect(w.find('[data-testid=empty]').exists()).toBe(true)
  })

  it('lỗi tải → thông báo và thử lại được', async () => {
    fetchMock.mockRejectedValueOnce(new ApiError(500, 'Máy chủ lỗi.', { code: 'server_error' }))
    const w = await mountWithBranch()
    expect(w.find('[role=alert]').text()).toContain('Máy chủ lỗi.')
    await w.findAll('button').find((b) => b.text() === 'Thử lại')!.trigger('click')
    await flushPromises()
    expect(w.findAll('[data-testid=area-row]')).toHaveLength(2)
  })

  it('bấm Thêm mở form; lưu xong đóng và tải lại', async () => {
    const w = await mountWithBranch()
    await w.findAll('button').find((b) => b.text() === 'Thêm khu vực')!.trigger('click')
    expect(w.find('[role=dialog]').exists()).toBe(true)
    await w
      .findComponent({ name: 'AreaFormDialog' })
      .vm.$emit('saved', { id: 3, name: 'Phòng VIP', sort: 3 })
    await flushPromises()
    expect(w.find('[role=dialog]').exists()).toBe(false)
    expect(fetchMock).toHaveBeenCalledTimes(2)
  })

  it('đưa khu vực đầu xuống → gọi reorderAreas với thứ tự mới', async () => {
    reorderMock.mockResolvedValue([
      { id: 2, name: 'Sân vườn', sort: 1 },
      { id: 1, name: 'Tầng 1', sort: 2 },
    ])
    const w = await mountWithBranch()
    await w.findAll('button[aria-label="Đưa xuống"]')[0]!.trigger('click')
    await flushPromises()
    expect(reorderMock).toHaveBeenCalledWith(2, [2, 1])
    const rows = w.findAll('[data-testid=area-row]')
    expect(rows[0]!.text()).toContain('Sân vườn')
  })

  it('reorder lỗi → khôi phục thứ tự cũ và báo lỗi', async () => {
    reorderMock.mockRejectedValue(new ApiError(500, 'Máy chủ lỗi.', { code: 'server_error' }))
    const w = await mountWithBranch()
    await w.findAll('button[aria-label="Đưa xuống"]')[0]!.trigger('click')
    await flushPromises()
    expect(w.find('[role=alert]').text()).toContain('Máy chủ lỗi.')
    const rows = w.findAll('[data-testid=area-row]')
    expect(rows[0]!.text()).toContain('Tầng 1')
  })

  it('nút lên ở dòng đầu và nút xuống ở dòng cuối bị khóa', async () => {
    const w = await mountWithBranch()
    expect(w.findAll('button[aria-label="Đưa lên"]')[0]!.attributes('disabled')).toBeDefined()
    expect(w.findAll('button[aria-label="Đưa xuống"]')[1]!.attributes('disabled')).toBeDefined()
  })

  it('xóa khu vực không còn bàn → biến mất khỏi danh sách', async () => {
    deleteMock.mockResolvedValue(undefined)
    const w = await mountWithBranch()
    await w.findAll('button').find((b) => b.text() === 'Xóa')!.trigger('click')
    const confirmBtn = w
      .find('[role=alertdialog]')
      .findAll('button')
      .find((b) => b.text() === 'Xóa')!
    await confirmBtn.trigger('click')
    await flushPromises()
    expect(deleteMock).toHaveBeenCalledWith(2, 1)
    expect(w.findAll('[data-testid=area-row]')).toHaveLength(1)
  })

  it('xóa khu vực còn bàn (409) → thông báo riêng, giữ nguyên danh sách', async () => {
    deleteMock.mockRejectedValue(new ApiError(409, 'Xung đột.', { code: 'area_not_empty' }))
    const w = await mountWithBranch()
    await w.findAll('button').find((b) => b.text() === 'Xóa')!.trigger('click')
    const confirmBtn = w
      .find('[role=alertdialog]')
      .findAll('button')
      .find((b) => b.text() === 'Xóa')!
    await confirmBtn.trigger('click')
    await flushPromises()
    expect(w.find('[role=alert]').text()).toContain('Khu vực còn bàn, hãy chuyển hoặc xóa bàn trước.')
    expect(w.findAll('[data-testid=area-row]')).toHaveLength(2)
  })
})
