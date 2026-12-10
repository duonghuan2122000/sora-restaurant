<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Button } from '@/components/ui/button'
import { ApiError } from '@/lib/api'
import { formatDate, formatVnd } from '@/lib/format'
import {
  defaultRange,
  fetchRevenue,
  validateRange,
  type RevenueGroup,
  type RevenueReport,
} from '@/lib/revenue'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const range = defaultRange()
const from = ref(range.from)
const to = ref(range.to)
const group = ref<RevenueGroup>('day')
const report = ref<RevenueReport | null>(null)
const loading = ref(false)
const error = ref('')

async function load() {
  report.value = null
  error.value = ''
  if (branchId.value === null) return
  error.value = validateRange(from.value, to.value)
  if (error.value) return
  loading.value = true
  try {
    report.value = await fetchRevenue(branchId.value, from.value, to.value, group.value)
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    loading.value = false
  }
}

watch([branchId, from, to, group], load)
onMounted(load)
</script>

<template>
  <div class="sora-revenue">
    <p v-if="branchId === null" class="sora-revenue__state" data-testid="no-branch">
      Chọn chi nhánh ở thanh trên để xem doanh thu.
    </p>

    <template v-else>
      <div class="sora-revenue__bar">
        <label>Từ <input v-model="from" type="date" data-testid="from" /></label>
        <label>Đến <input v-model="to" type="date" data-testid="to" /></label>
        <label>
          Xem theo
          <select v-model="group" data-testid="group">
            <option value="day">Ngày</option>
            <option value="week">Tuần</option>
            <option value="month">Tháng</option>
          </select>
        </label>
      </div>

      <p v-if="loading" class="sora-revenue__state" role="status">Đang tải doanh thu…</p>
      <div v-else-if="error" class="sora-revenue__state" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>

      <template v-else-if="report">
        <dl class="sora-revenue__totals" data-testid="totals">
          <div>
            <dt>Doanh thu</dt>
            <dd>{{ formatVnd(report.totals.revenue) }}</dd>
          </div>
          <div>
            <dt>Số phiên</dt>
            <dd>{{ report.totals.sessions }}</dd>
          </div>
          <div>
            <dt>Số món</dt>
            <dd>{{ report.totals.items }}</dd>
          </div>
          <div>
            <dt>Trung bình/phiên</dt>
            <dd>{{ formatVnd(report.totals.avg_per_session) }}</dd>
          </div>
        </dl>

        <div class="sora-revenue__scroll">
          <table class="sora-revenue__table">
            <thead>
              <tr>
                <th>{{ { day: 'Ngày', week: 'Tuần từ', month: 'Tháng từ' }[group] }}</th>
                <th>Phiên</th>
                <th>Món</th>
                <th>Doanh thu</th>
                <th>TB/phiên</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="d in report.days" :key="d.date" data-testid="day-row">
                <td>{{ formatDate(d.date + 'T00:00:00+07:00') }}</td>
                <td>{{ d.sessions }}</td>
                <td>{{ d.items }}</td>
                <td>{{ formatVnd(d.revenue) }}</td>
                <td>{{ formatVnd(d.avg_per_session) }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </template>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-revenue {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__bar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;

    input,
    select {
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

  &__totals {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 0.75rem;

    @media (min-width: 768px) {
      grid-template-columns: repeat(4, 1fr);
    }

    div {
      padding: 0.75rem;
      border: 1px solid var(--border);
      border-radius: 0.5rem;
    }

    dt {
      font-size: 0.875rem;
      color: var(--muted-foreground);
    }

    dd {
      font-size: 1.25rem;
      font-weight: 600;
    }
  }

  &__scroll {
    overflow-x: auto;
  }

  &__table {
    width: 100%;
    border-collapse: collapse;
    white-space: nowrap;

    th,
    td {
      padding: 0.5rem 0.75rem;
      text-align: right;
      border-bottom: 1px solid var(--border);
    }

    th:first-child,
    td:first-child {
      text-align: left;
    }
  }
}
</style>
