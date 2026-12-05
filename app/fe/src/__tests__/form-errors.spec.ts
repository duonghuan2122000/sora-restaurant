import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { ApiError } from '@/lib/api'
import { orphans, useFormErrors } from '@/lib/formErrors'
import FieldError from '@/components/FieldError.vue'

const validation = () =>
  new ApiError(422, 'Dữ liệu không hợp lệ.', {
    code: 'validation_failed',
    errors: { email: ['Email sai.', 'Email trùng.'], 'items.0.quantity': ['Sai.'], lạ: ['Lạ.'] },
  })

describe('useFormErrors', () => {
  it('gắn lỗi theo trường và thông báo chung', () => {
    const form = useFormErrors()
    form.setFromError(validation())
    expect(form.first('email')).toBe('Email sai.')
    expect(form.all('email')).toHaveLength(2)
    expect(form.all('items.0.quantity')).toEqual(['Sai.'])
    expect(form.all('khong-co')).toEqual([])
    expect(form.message.value).toBe('Dữ liệu không hợp lệ.')
    expect(form.hasErrors.value).toBe(true)
  })

  it('clearField chỉ xóa trường đó', () => {
    const form = useFormErrors()
    form.setFromError(validation())
    form.clearField('email')
    expect(form.all('email')).toEqual([])
    expect(form.all('items.0.quantity')).toEqual(['Sai.'])
  })

  it('clear xóa tất cả; setFromError mới thay lỗi cũ', () => {
    const form = useFormErrors()
    form.setFromError(validation())
    form.setFromError(new ApiError(403, 'Không có quyền.'))
    expect(form.all('email')).toEqual([])
    expect(form.message.value).toBe('Không có quyền.')
    form.clear()
    expect(form.hasErrors.value).toBe(false)
  })

  it('lỗi không phải ApiError cho thông báo chung tiếng Việt', () => {
    const form = useFormErrors()
    form.setFromError(new Error('boom'))
    expect(form.message.value).toBe('Đã có lỗi xảy ra, vui lòng thử lại.')
  })

  it('orphans gom lỗi của trường không có ô trên form', () => {
    expect(orphans(validation().errors, ['email', 'items.0.quantity'])).toEqual(['Lạ.'])
  })
})

describe('FieldError', () => {
  it('hiện từng thông báo; không render khi rỗng', () => {
    const wrapper = mount(FieldError, { props: { errors: ['A', 'B'] } })
    expect(wrapper.findAll('.sora-field-error__item').map((n) => n.text())).toEqual(['A', 'B'])
    expect(
      mount(FieldError, { props: { errors: [] } })
        .find('.sora-field-error')
        .exists(),
    ).toBe(false)
    expect(mount(FieldError).find('.sora-field-error').exists()).toBe(false)
  })
})
