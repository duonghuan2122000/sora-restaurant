// Giữ lỗi theo trường của một form (N-13). Dùng với `ApiError` từ `api.ts`.
import { computed, reactive, ref } from 'vue'
import { ApiError, type FieldErrors } from '@/lib/api'

/** Gom lỗi của các trường không có ô trên form thành các thông báo chung. */
export function orphans(errors: FieldErrors, fields: string[]): string[] {
  return Object.entries(errors)
    .filter(([field]) => !fields.includes(field))
    .flatMap(([, messages]) => messages)
}

export function useFormErrors() {
  const errors = reactive<FieldErrors>({})
  const message = ref('')

  function clear() {
    for (const key of Object.keys(errors)) delete errors[key]
    message.value = ''
  }

  function clearField(name: string) {
    delete errors[name]
  }

  /** Nhận lỗi bắt được; lỗi không phải ApiError chỉ cho thông báo chung. */
  function setFromError(error: unknown) {
    clear()
    if (error instanceof ApiError) {
      Object.assign(errors, error.errors)
      message.value = error.message
    } else {
      message.value = 'Đã có lỗi xảy ra, vui lòng thử lại.'
    }
  }

  const all = (name: string): string[] => errors[name] ?? []
  const first = (name: string): string | undefined => errors[name]?.[0]
  const hasErrors = computed(() => message.value !== '' || Object.keys(errors).length > 0)

  return { errors, message, hasErrors, clear, clearField, setFromError, all, first }
}
