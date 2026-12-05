import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import BrandView from '@/views/admin/BrandView.vue'
import { ApiError } from '@/lib/api'
import * as brand from '@/lib/brand'
import { routes } from '@/router'
import { installAuthGuard } from '@/router/guard'
import { useAuthStore, type AuthRole } from '@/stores/auth'

vi.mock('@/lib/brand', async (orig) => {
  const actual = await orig<typeof import('@/lib/brand')>()
  return {
    ...actual,
    fetchBrand: vi.fn<typeof actual.fetchBrand>(),
    saveBrand: vi.fn<typeof actual.saveBrand>(),
  }
})

const fetchMock = vi.mocked(brand.fetchBrand)
const saveMock = vi.mocked(brand.saveBrand)

const stored: brand.Brand = {
  name: 'Sora',
  logo_url: 'http://cdn/logo.png',
  cover_url: '',
  brand_color: '#D4380D',
}

async function mountIt() {
  const w = mount(BrandView, {
    global: { stubs: { ImageUploader: true } },
  })
  await flushPromises()
  return w
}

describe('BrandView', () => {
  beforeEach(() => {
    fetchMock.mockReset()
    saveMock.mockReset()
    fetchMock.mockResolvedValue({ ...stored })
  })

  it('hiện giá trị đang lưu và khóa nút Lưu khi chưa sửa', async () => {
    const w = await mountIt()
    expect((w.find('#sora-brand-name').element as HTMLInputElement).value).toBe('Sora')
    expect((w.find('#sora-brand-color').element as HTMLInputElement).value).toBe('#D4380D')
    expect(w.find('.sora-brand__title').text()).toBe('Sora')
    expect(w.find('button[type=submit]').attributes('disabled')).toBeDefined()
  })

  it('chưa có dữ liệu: ô trống', async () => {
    fetchMock.mockResolvedValue({ name: '', logo_url: '', cover_url: '', brand_color: '' })
    const w = await mountIt()
    expect((w.find('#sora-brand-name').element as HTMLInputElement).value).toBe('')
  })

  it('sửa tên và màu rồi lưu gửi đúng dữ liệu và báo đã lưu', async () => {
    saveMock.mockImplementation(async (b) => ({ ...b }))
    const w = await mountIt()
    await w.find('#sora-brand-name').setValue('Sora Quán')
    await w.find('#sora-brand-color').setValue('#112233')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(saveMock).toHaveBeenCalledWith({ ...stored, name: 'Sora Quán', brand_color: '#112233' })
    expect(w.find('.sora-brand__saved').exists()).toBe(true)
    expect(w.find('button[type=submit]').attributes('disabled')).toBeDefined()
  })

  it('ô chọn màu đồng bộ với ô nhập mã', async () => {
    const w = await mountIt()
    await w.find('input[type=color]').setValue('#00ff00')
    expect((w.find('#sora-brand-color').element as HTMLInputElement).value).toBe('#00ff00')
  })

  it('giá trị sai bị chặn, không gọi API, lỗi hiện dưới ô', async () => {
    const w = await mountIt()
    await w.find('#sora-brand-name').setValue('')
    await w.find('#sora-brand-color').setValue('xanh')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(saveMock).not.toHaveBeenCalled()
    expect(w.text()).toContain('Vui lòng nhập tên thương hiệu.')
    expect(w.text()).toContain('#RRGGBB')
  })

  it('lỗi 422 theo trường hiện đúng ô và giữ nội dung đang nhập', async () => {
    saveMock.mockRejectedValue(
      new ApiError(422, 'Dữ liệu không hợp lệ.', { errors: { name: ['Tên đã bị trùng.'] } }),
    )
    const w = await mountIt()
    await w.find('#sora-brand-name').setValue('Khác')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('Tên đã bị trùng.')
    expect((w.find('#sora-brand-name').element as HTMLInputElement).value).toBe('Khác')
    expect(w.find('.sora-brand__saved').exists()).toBe(false)
  })

  it('lỗi mạng khi lưu: báo lỗi chung, giữ nội dung, cho lưu lại', async () => {
    saveMock.mockRejectedValue(new ApiError(0, 'Không kết nối được máy chủ.', {}))
    const w = await mountIt()
    await w.find('#sora-brand-name').setValue('Khác')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.find('.sora-brand__error').text()).toContain('Không kết nối')
    expect(w.find('button[type=submit]').attributes('disabled')).toBeUndefined()
  })

  it('lỗi khi tải: báo lỗi và thử lại được', async () => {
    fetchMock.mockRejectedValueOnce(new ApiError(0, 'Không kết nối được máy chủ.', {}))
    const w = await mountIt()
    expect(w.find('[role=alert]').text()).toContain('Không kết nối')
    await w.find('[role=alert] button').trigger('click')
    await flushPromises()
    expect((w.find('#sora-brand-name').element as HTMLInputElement).value).toBe('Sora')
  })

  it('xóa logo rồi lưu gửi logo rỗng', async () => {
    saveMock.mockImplementation(async (b) => ({ ...b }))
    const w = await mountIt()
    const uploaders = w.findAllComponents({ name: 'ImageUploader' })
    uploaders[0]!.vm.$emit('update:modelValue', null)
    await flushPromises()
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(saveMock).toHaveBeenCalledWith({ ...stored, logo_url: '' })
  })

  it('tải ảnh bìa mới cập nhật dữ liệu gửi đi', async () => {
    saveMock.mockImplementation(async (b) => ({ ...b }))
    const w = await mountIt()
    const uploaders = w.findAllComponents({ name: 'ImageUploader' })
    uploaders[1]!.vm.$emit('update:modelValue', 'http://cdn/cover.png')
    await flushPromises()
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(saveMock).toHaveBeenCalledWith({ ...stored, cover_url: 'http://cdn/cover.png' })
  })
})

describe('quyền xem màn thương hiệu', () => {
  async function visit(role: AuthRole) {
    const pinia = createPinia()
    setActivePinia(pinia)
    const auth = useAuthStore()
    auth.user = {
      id: 1,
      name: 'U',
      email: null,
      phone: null,
      role,
      branches: [{ id: 1, code: 'q1', name: 'Q1', station: null }],
    }
    auth.init = vi.fn<() => Promise<void>>().mockResolvedValue()
    const router = createRouter({ history: createMemoryHistory(), routes })
    installAuthGuard(router)
    await router.push('/admin/brand')
    return router
  }

  it('owner vào được', async () => {
    expect((await visit('owner')).currentRoute.value.path).toBe('/admin/brand')
  })

  it('manager bị chuyển về /admin', async () => {
    expect((await visit('manager')).currentRoute.value.path).toBe('/admin')
  })
})
