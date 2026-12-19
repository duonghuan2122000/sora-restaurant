import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import MenuItemFormDialog from '@/components/admin/MenuItemFormDialog.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/menuItems'
import * as branchesLib from '@/lib/branches'

vi.mock('@/lib/menuItems', async (orig) => {
  const actual = await orig<typeof import('@/lib/menuItems')>()
  return {
    ...actual,
    createMenuItem: vi.fn<typeof actual.createMenuItem>(),
    updateMenuItem: vi.fn<typeof actual.updateMenuItem>(),
    fetchPriceOverrides: vi.fn<typeof actual.fetchPriceOverrides>(),
    updateBasePrice: vi.fn<typeof actual.updateBasePrice>(),
  }
})
vi.mock('@/lib/branches', async (orig) => {
  const actual = await orig<typeof import('@/lib/branches')>()
  return { ...actual, fetchBranchList: vi.fn<typeof actual.fetchBranchList>() }
})
const createMock = vi.mocked(lib.createMenuItem)
const updateMock = vi.mocked(lib.updateMenuItem)
const branchesMock = vi.mocked(branchesLib.fetchBranchList)
const cats = [{ id: 1, name: 'Món chính', sort: 1, visible: true, time_from: null, time_to: null }]
const saved = { id: 9 } as lib.MenuItem

beforeEach(() => {
  vi.clearAllMocks()
  branchesMock.mockResolvedValue([])
})

const fill = async (w: ReturnType<typeof mount>, v: Record<string, string>) => {
  for (const [name, val] of Object.entries(v)) await w.find(`[name=${name}]`).setValue(val)
}

describe('validateMenuItem / payload', () => {
  const base = { ...lib.emptyMenuItemInput(), category_id: 1, name: 'Phở', price: '50000' }
  it('hợp lệ', () => expect(lib.validateMenuItem(base)).toEqual({}))
  it('giá gốc phải lớn hơn giá bán', () =>
    expect(lib.validateMenuItem({ ...base, compare_price: '50000' }).compare_price).toBeDefined())
  it('thiếu tên, danh mục, giá sai', () => {
    const e = lib.validateMenuItem({ ...base, name: ' ', category_id: null, price: '1.5' })
    expect(Object.keys(e).sort()).toEqual(['category_id', 'name', 'price'])
  })
  it('mô tả > 300 và giờ lẻ cặp', () => {
    const e = lib.validateMenuItem({ ...base, description: 'a'.repeat(301), time_from: '08:00' })
    expect(e.description).toBeDefined()
    expect(e.time_to).toBeDefined()
  })
  it('payload: giá số nguyên, ô trống thành null', () => {
    expect(lib.buildMenuItemPayload({ ...base, labels: ['spicy'] })).toMatchObject({
      price: 50000,
      compare_price: null,
      description: null,
      image_url: null,
      time_from: null,
      labels: ['spicy'],
    })
  })
  it('ảnh: chỉ nhận URL http(s) tối đa 500 ký tự', () => {
    expect(lib.validateMenuItem({ ...base, image_url: 'https://cdn.sora.test/a.webp' })).toEqual({})
    expect(lib.validateMenuItem({ ...base, image_url: '/uploads/a.webp' }).image_url).toBeDefined()
    expect(lib.validateMenuItem({ ...base, image_url: 'javascript:alert(1)' }).image_url).toBeDefined()
    expect(lib.validateMenuItem({ ...base, image_url: 'https://x.test/' + 'a'.repeat(500) }).image_url).toBeDefined()
  })
  it('payload: ảnh được cắt khoảng trắng, rỗng thành null', () => {
    expect(lib.buildMenuItemPayload({ ...base, image_url: '  https://cdn.sora.test/a.webp ' })).toMatchObject({
      image_url: 'https://cdn.sora.test/a.webp',
    })
    expect(lib.buildMenuItemPayload({ ...base, image_url: '  ' })).toMatchObject({ image_url: null })
  })
})

describe('MenuItemFormDialog', () => {
  it('tạo món gửi đúng dữ liệu và phát saved', async () => {
    createMock.mockResolvedValue(saved)
    const w = mount(MenuItemFormDialog, { props: { categories: cats } })
    await fill(w, { name: 'Phở bò', category_id: '1', price: '55000' })
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(createMock).toHaveBeenCalledOnce()
    expect(w.emitted('saved')).toBeTruthy()
  })
  it('không gửi khi thiếu trường bắt buộc', async () => {
    const w = mount(MenuItemFormDialog, { props: { categories: cats } })
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(createMock).not.toHaveBeenCalled()
    expect(w.text()).toContain('Vui lòng nhập tên món.')
  })
  it('sửa món gọi updateMenuItem', async () => {
    updateMock.mockResolvedValue(saved)
    const item = {
      id: 3, category_id: 1, name: 'A', price: 1000, compare_price: null, description: null,
      image_url: null, labels: [], station: 'bar', status: 'on_sale', time_from: null, time_to: null, sort: 1,
    } as lib.MenuItem
    const w = mount(MenuItemFormDialog, { props: { categories: cats, item } })
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(updateMock).toHaveBeenCalledWith(3, expect.objectContaining({ name: 'A' }))
  })
  it('chọn ảnh qua ImageUploader → gửi image_url khi lưu', async () => {
    updateMock.mockResolvedValue(saved)
    const item = {
      id: 3, category_id: 1, name: 'A', price: 1000, compare_price: null, description: null,
      image_url: 'https://cdn.sora.test/cu.webp', labels: [], station: 'bar', status: 'on_sale',
      time_from: null, time_to: null, sort: 1,
    } as lib.MenuItem
    const stub = defineComponent({
      name: 'ImageUploader',
      props: ['modelValue'],
      emits: ['update:modelValue'],
      template: '<button type="button" data-testid="pick-image" @click="$emit(\'update:modelValue\', \'https://cdn.sora.test/moi.webp\')">chọn</button>',
    })
    const w = mount(MenuItemFormDialog, { props: { categories: cats, item }, global: { stubs: { ImageUploader: stub } } })
    expect(w.findComponent({ name: 'ImageUploader' }).props('modelValue')).toBe('https://cdn.sora.test/cu.webp')
    await w.find('[data-testid=pick-image]').trigger('click')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(updateMock).toHaveBeenCalledWith(3, expect.objectContaining({ image_url: 'https://cdn.sora.test/moi.webp' }))
  })
  it('lỗi 422 ở ảnh hiện dưới ô ảnh', async () => {
    createMock.mockRejectedValue(
      new ApiError(422, 'Dữ liệu không hợp lệ', {
        code: 'validation_failed',
        errors: { image_url: ['Đường dẫn ảnh phải là URL http:// hoặc https://.'] },
      }),
    )
    const w = mount(MenuItemFormDialog, { props: { categories: cats } })
    await fill(w, { name: 'Phở', category_id: '1', price: '1000' })
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('Đường dẫn ảnh phải là URL http:// hoặc https://.')
  })
  it('lỗi 422 hiện dưới ô', async () => {
    createMock.mockRejectedValue(
      new ApiError(422, 'Dữ liệu không hợp lệ', {
        code: 'validation_failed',
        errors: { name: ['Tên món đã tồn tại.'] },
      }),
    )
    const w = mount(MenuItemFormDialog, { props: { categories: cats } })
    await fill(w, { name: 'Phở', category_id: '1', price: '1000' })
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('Tên món đã tồn tại.')
  })
})

describe('BR-13: xác nhận đổi giá chung', () => {
  const item = { id: 5, category_id: 1, name: 'Phở', price: 50000, compare_price: null, description: null,
    image_url: null, labels: [], station: 'kitchen', status: 'on_sale', time_from: null, time_to: null, sort: 1 } as lib.MenuItem
  const mk = () => mount(MenuItemFormDialog, { props: { item, categories: cats } })
  const submitNewPrice = async (w: ReturnType<typeof mk>) => {
    await fill(w, { price: '55000' })
    await w.find('form').trigger('submit')
    await flushPromises()
  }
  const q1 = [{ branch_id: 2, branch_name: 'Q1', price: 60000 }]

  it('có chi nhánh giữ giá riêng → hiện màn xác nhận, mặc định giữ', async () => {
    vi.mocked(lib.fetchPriceOverrides).mockResolvedValue(q1)
    updateMock.mockResolvedValue({ ...item })
    vi.mocked(lib.updateBasePrice).mockResolvedValue({})
    const w = mk()
    await submitNewPrice(w)
    expect(w.find('[data-testid=kept-branches]').text()).toContain('Q1')
    expect(updateMock).not.toHaveBeenCalled()
    await w.find('[data-testid=confirm-price]').trigger('click')
    await flushPromises()
    expect(lib.updateBasePrice).toHaveBeenCalledWith(5, 55000, false)
    expect(w.emitted('saved')).toBeTruthy()
  })

  it('chọn đè → gửi override = true', async () => {
    vi.mocked(lib.fetchPriceOverrides).mockResolvedValue(q1)
    updateMock.mockResolvedValue({ ...item })
    vi.mocked(lib.updateBasePrice).mockResolvedValue({})
    const w = mk()
    await submitNewPrice(w)
    await w.find('[name=override_branches]').setValue(true)
    await w.find('[data-testid=confirm-price]').trigger('click')
    await flushPromises()
    expect(lib.updateBasePrice).toHaveBeenCalledWith(5, 55000, true)
  })

  it('không có giá riêng → lưu thẳng, không hỏi', async () => {
    vi.mocked(lib.fetchPriceOverrides).mockResolvedValue([])
    updateMock.mockResolvedValue({ ...item })
    vi.mocked(lib.updateBasePrice).mockResolvedValue({})
    const w = mk()
    await submitNewPrice(w)
    expect(w.find('[data-testid=kept-branches]').exists()).toBe(false)
    expect(lib.updateBasePrice).toHaveBeenCalledWith(5, 55000, false)
  })
})

describe('C-16: phạm vi chi nhánh khi thêm món', () => {
  const branch = (id: number, name: string): branchesLib.Branch => ({
    id,
    code: `b${id}`,
    name,
    address: null,
    phone: null,
    status: 'active',
    ordering_enabled: true,
    auto_confirm: false,
    kitchen_alert_minutes: 15,
  })
  const mountNew = async () => {
    branchesMock.mockResolvedValue([branch(1, 'Sora Q1'), branch(2, 'Sora Q3')])
    const w = mount(MenuItemFormDialog, { props: { categories: cats } })
    await flushPromises()
    await fill(w, { name: 'Phở bò', category_id: '1', price: '55000' })
    return w
  }

  it('mặc định tất cả chi nhánh, không gửi branch_ids', async () => {
    createMock.mockResolvedValue(saved)
    const w = await mountNew()
    expect(w.find('[data-testid=branch-scope]').text()).toContain('Tất cả chi nhánh')
    expect((w.find('input[name="branch_scope"][value="all"]').element as HTMLInputElement).checked).toBe(true)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(createMock).toHaveBeenCalledOnce()
    expect(createMock.mock.calls[0]![1]).toBeNull()
  })

  it('chọn một số chi nhánh → gửi đúng branch_ids', async () => {
    createMock.mockResolvedValue(saved)
    const w = await mountNew()
    await w.find('input[name="branch_scope"][value="selected"]').setValue(true)
    await w.find('input[name="branch_ids"][value="2"]').setValue(true)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(createMock).toHaveBeenCalledWith(expect.objectContaining({ name: 'Phở bò' }), [2])
  })

  it('chọn một số chi nhánh mà không tích gì → báo lỗi, không gọi API', async () => {
    const w = await mountNew()
    await w.find('input[name="branch_scope"][value="selected"]').setValue(true)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(createMock).not.toHaveBeenCalled()
    expect(w.text()).toContain('Chọn ít nhất một chi nhánh.')
  })

  it('sửa món không hiện mục phạm vi chi nhánh', async () => {
    const item = { id: 3, category_id: 1, name: 'A', price: 1000, compare_price: null, description: null,
      image_url: null, labels: [], station: 'bar', status: 'on_sale', time_from: null, time_to: null, sort: 1 } as lib.MenuItem
    const w = mount(MenuItemFormDialog, { props: { categories: cats, item } })
    await flushPromises()
    expect(w.find('[data-testid=branch-scope]').exists()).toBe(false)
    expect(branchesMock).not.toHaveBeenCalled()
  })
})
