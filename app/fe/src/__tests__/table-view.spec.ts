import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import TableListView from '@/views/admin/TableListView.vue'
import TableBulkDialog from '@/components/admin/TableBulkDialog.vue'
import { ApiError } from '@/lib/api'
import * as areasLib from '@/lib/areas'
import * as qrLib from '@/lib/qr'
import * as tablesLib from '@/lib/tables'
import { useAuthStore, type AuthBranch } from '@/stores/auth'

vi.mock('@/lib/areas', async (orig) => {
  const actual = await orig<typeof import('@/lib/areas')>()
  return { ...actual, fetchAreas: vi.fn<typeof actual.fetchAreas>() }
})
vi.mock('@/lib/qr', async (orig) => {
  const actual = await orig<typeof import('@/lib/qr')>()
  return { ...actual, downloadQr: vi.fn<typeof actual.downloadQr>() }
})
vi.mock('@/lib/tables', async (orig) => {
  const actual = await orig<typeof import('@/lib/tables')>()
  return {
    ...actual,
    fetchTables: vi.fn<typeof actual.fetchTables>(),
    bulkCreateTables: vi.fn<typeof actual.bulkCreateTables>(),
    rotateTableQr: vi.fn<typeof actual.rotateTableQr>(),
  }
})

const fetchAreasMock = vi.mocked(areasLib.fetchAreas)
const fetchTablesMock = vi.mocked(tablesLib.fetchTables)
const bulkMock = vi.mocked(tablesLib.bulkCreateTables)
const rotateMock = vi.mocked(tablesLib.rotateTableQr)
const downloadQrMock = vi.mocked(qrLib.downloadQr)

const branch: AuthBranch = { id: 2, code: 'sora-q1', name: 'Sora Q1', station: null }
const areas = [
  { id: 1, name: 'Tầng 1', sort: 1 },
  { id: 2, name: 'Sân vườn', sort: 2 },
]
const table = (id: number, name: string, area_id: number, active = true): tablesLib.Table => ({
  id,
  name,
  area_id,
  seats: 4,
  qr_token: 'x'.repeat(12),
  active,
})

async function mountWithBranch(branches: AuthBranch[] = [branch]) {
  setActivePinia(createPinia())
  useAuthStore().user = { id: 1, name: 'U', email: null, phone: null, role: 'manager', branches }
  const w = mount(TableListView)
  await flushPromises()
  return w
}

describe('TableListView', () => {
  beforeEach(() => {
    fetchAreasMock.mockReset().mockResolvedValue(areas)
    fetchTablesMock.mockReset().mockResolvedValue([
      table(1, 'B01', 1),
      table(2, 'B02', 1, false),
      table(3, 'S01', 2),
    ])
    bulkMock.mockReset()
    rotateMock.mockReset()
    downloadQrMock.mockReset().mockResolvedValue()
  })

  it('tải QR chung chi nhánh PNG/SVG đúng URL và tên file (D-09)', async () => {
    const w = await mountWithBranch()
    await w.find('[data-testid=download-branch-qr-png]').trigger('click')
    await flushPromises()
    expect(downloadQrMock).toHaveBeenCalledWith(
      `${window.location.origin}/m/b/sora-q1`,
      'chi-nhanh',
      'png',
    )
    await w.find('[data-testid=download-branch-qr-svg]').trigger('click')
    await flushPromises()
    expect(downloadQrMock).toHaveBeenLastCalledWith(
      `${window.location.origin}/m/b/sora-q1`,
      'chi-nhanh',
      'svg',
    )
  })

  it('đổi QR: hủy xác nhận thì không gọi API', async () => {
    vi.spyOn(window, 'confirm').mockReturnValue(false)
    const w = await mountWithBranch()
    await w.find('[data-testid=rotate-qr]').trigger('click')
    expect(rotateMock).not.toHaveBeenCalled()
  })

  it('đổi QR: xác nhận thì gọi API và báo thành công', async () => {
    vi.spyOn(window, 'confirm').mockReturnValue(true)
    rotateMock.mockResolvedValue({ ...table(1, 'B01', 1), qr_token: 'y'.repeat(12) })
    const w = await mountWithBranch()
    await w.find('[data-testid=rotate-qr]').trigger('click')
    await flushPromises()
    expect(rotateMock).toHaveBeenCalledWith(2, 1)
    expect(w.find('[role=status]').text()).toContain('Đã đổi QR bàn B01')
  })

  it('đổi QR: lỗi API hiện thông báo', async () => {
    vi.spyOn(window, 'confirm').mockReturnValue(true)
    rotateMock.mockRejectedValue(new ApiError(403, 'Không có quyền.', { code: 'forbidden' }))
    const w = await mountWithBranch()
    await w.find('[data-testid=rotate-qr]').trigger('click')
    await flushPromises()
    expect(w.find('[role=status]').text()).toContain('Không có quyền')
  })

  it('chưa chọn chi nhánh → không gọi API', async () => {
    const w = await mountWithBranch([])
    expect(w.find('[data-testid=no-branch]').exists()).toBe(true)
    expect(fetchTablesMock).not.toHaveBeenCalled()
  })

  it('nhóm bàn theo khu vực và đánh dấu bàn tắt', async () => {
    const w = await mountWithBranch()
    expect(fetchTablesMock).toHaveBeenCalledWith(2)
    const groups = w.findAll('[data-testid=area-group]')
    expect(groups).toHaveLength(2)
    expect(groups[0]!.text()).toContain('Tầng 1')
    expect(groups[0]!.findAll('[data-testid=table-row]')).toHaveLength(2)
    expect(groups[0]!.text()).toContain('Tắt')
    expect(groups[1]!.text()).not.toContain('Tắt')
  })

  it('mở hộp thoại tạo hàng loạt và gửi dãy đúng', async () => {
    bulkMock.mockResolvedValue([table(9, 'B03', 1)])
    const w = await mountWithBranch()
    await w.find('button').trigger('click')
    const dialog = w.findComponent(TableBulkDialog)
    expect(dialog.exists()).toBe(true)
    await dialog.find('input[name=from]').setValue('3')
    await dialog.find('input[name=to]').setValue('4')
    await dialog.find('form').trigger('submit')
    await flushPromises()
    expect(bulkMock).toHaveBeenCalledWith(2, 1, ['B03', 'B04'])
    expect(w.find('[role=status]').text()).toContain('Đã tạo 1 bàn')
  })
})

describe('TableBulkDialog', () => {
  it('API báo tên trùng → hiện đúng thông báo và giữ dữ liệu', async () => {
    bulkMock.mockReset().mockRejectedValue(
      new ApiError(422, 'Dữ liệu không hợp lệ.', {
        code: 'validation_failed',
        errors: { names: ['Tên bàn B07 đã tồn tại.'] },
      }),
    )
    const w = mount(TableBulkDialog, { props: { branchId: 2, areas } })
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('Tên bàn B07 đã tồn tại.')
    expect((w.find('input[name=prefix]').element as HTMLInputElement).value).toBe('B')
    expect(w.emitted('saved')).toBeUndefined()
  })

  it('nút tạo bị khóa khi đang gửi, không gửi lặp', async () => {
    let resolve!: (v: tablesLib.Table[]) => void
    bulkMock.mockReset().mockReturnValue(new Promise((r) => (resolve = r)))
    const w = mount(TableBulkDialog, { props: { branchId: 2, areas } })
    await w.find('form').trigger('submit')
    await w.find('form').trigger('submit')
    expect(bulkMock).toHaveBeenCalledTimes(1)
    resolve([])
    await flushPromises()
    expect(w.emitted('saved')).toHaveLength(1)
  })

  it('dãy vượt giới hạn → chặn tại giao diện', async () => {
    bulkMock.mockReset()
    const w = mount(TableBulkDialog, { props: { branchId: 2, areas } })
    await w.find('input[name=to]').setValue('99')
    await w.find('form').trigger('submit')
    expect(bulkMock).not.toHaveBeenCalled()
    expect(w.text()).toContain(`tối đa ${tablesLib.BULK_MAX}`)
  })
})
