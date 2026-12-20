<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Button } from '@/components/ui/button'
import { ApiError } from '@/lib/api'
import { defaultRange, validateRange } from '@/lib/revenue'
import { fetchServiceTimes, formatDuration, type ServiceTimeReport } from '@/lib/serviceTimes'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const range = defaultRange()
const from = ref(range.from)
const to = ref(range.to)
const report = ref<ServiceTimeReport | null>(null)
const loading = ref(false)
const error = ref('')
// Chỉ nhận kết quả của lần gọi mới nhất.
let seq = 0

const STAGES = [
  ['confirm', 'Gọi → xác nhận'],
  ['prepare', 'Xác nhận → sẵn sàng'],
  ['serve', 'Sẵn sàng → phục vụ'],
  ['total', 'Tổng: gọi → phục vụ'],
] as const

async function load() {
  const mine = ++seq
  report.value = null
  error.value = ''
  loading.value = false
  if (branchId.value === null) return
  error.value = validateRange(from.value, to.value)
  if (error.value) return
  loading.value = true
  try {
    const res = await fetchServiceTimes(branchId.value, { from: from.value, to: to.value })
    if (mine === seq) report.value = res
  } catch (e) {
    if (mine === seq) {
      error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
    }
  } finally {
    if (mine === seq) loading.value = false
  }
}

watch([branchId, from, to], load, { immediate: true })
</script>

<template>
  <div class="sora-service-times">
    <p v-if="branchId === null" class="sora-service-times__state" data-testid="no-branch">
      Chọn chi nhánh ở thanh trên để xem thời gian phục vụ.
    </p>

    <template v-else>
      <div class="sora-service-times__bar">
        <label>Từ <input v-model="from" type="date" data-testid="from" /></label>
        <label>Đến <input v-model="to" type="date" data-testid="to" /></label>
      </div>

      <p v-if="loading" class="sora-service-times__state" role="status">Đang tải báo cáo…</p>
      <div v-else-if="error" class="sora-service-times__state" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <template v-else-if="report">
        <p v-if="!report.lines" class="sora-service-times__state" data-testid="empty">
          Chưa có món nào được phục vụ trong khoảng đã chọn.
        </p>
        <template v-else>
          <p>{{ report.branch_name }}: trung bình trên {{ report.lines }} dòng món đã phục vụ</p>
          <dl class="sora-service-times__list">
            <div
              v-for="[key, label] in STAGES"
              :key="key"
              class="sora-service-times__card"
              :data-testid="key"
            >
              <dt class="sora-service-times__label">{{ label }}</dt>
              <dd class="sora-service-times__value">{{ formatDuration(report[key].seconds) }}</dd>
            </div>
          </dl>
        </template>
      </template>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-service-times {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__bar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;

    input {
      margin-left: 0.25rem;
      padding: 0.25rem 0.5rem;
      border: 1px solid var(--border);
      border-radius: 0.375rem;
      background: transparent;
    }
  }

  &__state {
    padding: 2rem 0;
    text-align: center;
    color: var(--muted-foreground);
  }

  &__list {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
    gap: 0.75rem;
  }

  &__card {
    padding: 1rem;
    border: 1px solid var(--border);
    border-radius: 0.5rem;
  }

  &__label {
    color: var(--muted-foreground);
  }

  &__value {
    font-size: 1.5rem;
    font-weight: 600;
  }
}
</style>
