<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { Button } from '@/components/ui/button'
import { ApiError } from '@/lib/api'
import { formatVnd } from '@/lib/format'
import { defaultRange, fetchChainRevenue, validateRange, type ChainRevenue } from '@/lib/revenue'

const range = defaultRange()
const from = ref(range.from)
const to = ref(range.to)
const report = ref<ChainRevenue | null>(null)
const loading = ref(false)
const error = ref('')

async function load() {
  report.value = null
  error.value = validateRange(from.value, to.value)
  if (error.value) return
  loading.value = true
  try {
    report.value = await fetchChainRevenue(from.value, to.value)
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    loading.value = false
  }
}

watch([from, to], load)
onMounted(load)
</script>

<template>
  <div class="sora-chain">
    <div class="sora-chain__bar">
      <label>Từ <input v-model="from" type="date" data-testid="from" /></label>
      <label>Đến <input v-model="to" type="date" data-testid="to" /></label>
    </div>
    <p v-if="loading" role="status">Đang tải doanh thu…</p>
    <div v-else-if="error" role="alert">
      <p>{{ error }}</p>
      <Button variant="outline" @click="load">Thử lại</Button>
    </div>
    <template v-else-if="report">
      <p data-testid="chain-total">Toàn chuỗi: {{ formatVnd(report.totals.revenue) }}</p>
      <table class="sora-chain__table">
        <thead>
          <tr>
            <th>Chi nhánh</th>
            <th>Phiên</th>
            <th>Món</th>
            <th>Doanh thu</th>
            <th>TB/phiên</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="b in report.branches" :key="b.branch_id" data-testid="branch-row">
            <td>{{ b.name }}</td>
            <td>{{ b.sessions }}</td>
            <td>{{ b.items }}</td>
            <td>{{ formatVnd(b.revenue) }}</td>
            <td>{{ formatVnd(b.avg_per_session) }}</td>
          </tr>
        </tbody>
      </table>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-chain {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__bar {
    display: flex;
    gap: 0.75rem;
  }

  &__table {
    width: 100%;
    border-collapse: collapse;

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
