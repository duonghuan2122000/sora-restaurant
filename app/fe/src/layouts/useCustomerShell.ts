import {
  computed,
  onBeforeUnmount,
  onMounted,
  ref,
  watchEffect,
  type MaybeRefOrGetter,
  toValue,
} from 'vue'

/** Id vùng thanh dưới trong CustomerLayout, nơi CustomerFooter teleport nội dung vào. */
export const CUSTOMER_FOOTER_ID = 'sora-customer-footer'

const subtitle = ref('')
const footerCount = ref(0)

/** Trạng thái dùng chung của khung khách (đầu trang, thanh dưới). */
export function useCustomerShell() {
  return {
    subtitle,
    hasFooter: computed(() => footerCount.value > 0),
  }
}

/** Màn hình con gọi để đặt dòng phụ đầu trang (chi nhánh · bàn); tự xóa khi rời màn hình. */
export function useCustomerSubtitle(value: MaybeRefOrGetter<string>) {
  watchEffect(() => {
    subtitle.value = toValue(value)
  })
  onBeforeUnmount(() => {
    subtitle.value = ''
  })
}

/** Đăng ký một footer đang hiện (để khung biết cần hiện thanh dưới). */
export function useFooterRegistration() {
  onMounted(() => {
    footerCount.value++
  })
  onBeforeUnmount(() => {
    footerCount.value--
  })
}

/** Chỉ dùng trong test. */
export function resetCustomerShell() {
  subtitle.value = ''
  footerCount.value = 0
}
