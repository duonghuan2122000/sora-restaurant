import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import Section from '@/components/admin/ItemOptionGroupsSection.vue'
import Dialog from '@/components/admin/MenuItemFormDialog.vue'
import * as lib from '@/lib/optionGroups'
import type { MenuItem } from '@/lib/menuItems'

vi.mock('@/lib/optionGroups', async (orig) => {
  const a = await orig<typeof import('@/lib/optionGroups')>()
  return {
    ...a,
    fetchOptionGroups: vi.fn<typeof a.fetchOptionGroups>(),
    fetchItemGroups: vi.fn<typeof a.fetchItemGroups>(),
    attachGroup: vi.fn<typeof a.attachGroup>(),
    detachGroup: vi.fn<typeof a.detachGroup>(),
    reorderItemGroups: vi.fn<typeof a.reorderItemGroups>(),
  }
})
const g = (id: number, name: string) => ({ id, name, min_select: 1, max_select: 1, options: [] })
const [a, b, c] = [g(1, 'Đường'), g(2, 'Đá'), g(3, 'Topping')]

beforeEach(() => {
  vi.clearAllMocks()
  vi.mocked(lib.fetchOptionGroups).mockResolvedValue([a, b, c])
  vi.mocked(lib.fetchItemGroups).mockResolvedValue([a, b])
})
const mountIt = async () => {
  const w = mount(Section, { props: { itemId: 7 } })
  await flushPromises()
  return w
}

describe('ItemOptionGroupsSection', () => {
  it('liệt kê nhóm đã gắn; select chỉ còn nhóm chưa gắn', async () => {
    const w = await mountIt()
    expect(w.findAll('[data-testid=attached-group]')).toHaveLength(2)
    expect(w.findAll('select option').map((o) => o.text())).toEqual(['Chọn nhóm để gắn', 'Topping'])
  })
  it('gắn nhóm mới', async () => {
    vi.mocked(lib.attachGroup).mockResolvedValue([a, b, c])
    const w = await mountIt()
    await w.find('select').setValue(3)
    await w.find('[data-testid=attach]').trigger('click')
    await flushPromises()
    expect(lib.attachGroup).toHaveBeenCalledWith(7, 3)
    expect(w.findAll('[data-testid=attached-group]')).toHaveLength(3)
  })
  it('bỏ gắn', async () => {
    vi.mocked(lib.detachGroup).mockResolvedValue()
    const w = await mountIt()
    await w.findAll('[data-testid=detach]')[0]!.trigger('click')
    await flushPromises()
    expect(lib.detachGroup).toHaveBeenCalledWith(7, 1)
    expect(w.findAll('[data-testid=attached-group]')).toHaveLength(1)
  })
  it('đổi thứ tự gửi đủ ids; lỗi hiện thông báo', async () => {
    vi.mocked(lib.reorderItemGroups).mockRejectedValue(new Error('Lỗi mạng'))
    const w = await mountIt()
    await w.findAll('[data-testid=down]')[0]!.trigger('click')
    await flushPromises()
    expect(lib.reorderItemGroups).toHaveBeenCalledWith(7, [2, 1])
    expect(w.find('[role=alert]').text()).toBe('Lỗi mạng')
  })
})

describe('MenuItemFormDialog', () => {
  it('chỉ hiện phần nhóm khi sửa món', async () => {
    const create = mount(Dialog, { props: { categories: [] } })
    expect(create.find('[data-testid=item-groups]').exists()).toBe(false)
    const edit = mount(Dialog, { props: { categories: [], item: { id: 7, name: 'x', price: 0, labels: [] } as unknown as MenuItem } })
    await flushPromises()
    expect(edit.find('[data-testid=item-groups]').exists()).toBe(true)
  })
})
