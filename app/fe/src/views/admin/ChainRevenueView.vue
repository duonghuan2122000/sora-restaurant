<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Button } from '@/components/ui/button'
import { ApiError } from '@/lib/api'
import { formatVnd } from '@/lib/format'
import {
  compareBranches,
  defaultRange,
  fetchChainRevenue,
  validateRange,
  type ChainRevenue,
  type CompareColumn,
} from '@/lib/revenue'

const COLUMNS: { key: CompareColumn; label: string }[] = [
  { key: 'sessions', label: 'Phiên' },
  { key: 'items', label: 'Món' },
  { key: 'revenue', label: 'Doanh thu' },
  { key: 'avg_per_session', label: 'TB/phiên' },
]

const range = defaultRange()
const from = ref(range.from)
const to = ref(range.to)
const report = ref<ChainRevenue | null>(null)
const loading = ref(false)
const error = ref('')
const sortBy = ref<CompareColumn | null>(null)
const sortDir = ref<'asc' | 'desc'>('asc')

function sortByColumn(col: CompareColumn) {
  if (sortBy.value === col) {
    sortDir.value = sortDir.value === 'asc' ? 'desc' : 'asc'
  } else {
    sortBy.value = col
    sortDir.value = 'asc'
  }
}

const marks = computed(() => (report.value ? compareBranches(report.value.branches) : new Map()))

const sortedBranches = computed(() => {
  const branches = report.value?.branches ?? []
  if (!sortBy.value) return branches
  const col = sortBy.value
  const dir = sortDir.value === 'asc' ? 1 : -1
  return [...branches].sort((a, b) => (a[col] - b[col]) * dir)
})

const branchCount = computed(() => report.value?.branches.length ?? 0)
function avgPerBranch(col: CompareColumn): number {
  if (!report.value || branchCount.value === 0) return 0
  return Math.round(report.value.totals[col] / branchCount.value)
}

async function load() {
  report.value = null
  error.value = validateRange(from.value, to.value)
  if (error.value) return
  loading.value = true
  try {
    report.value = await fetchChainRevenue(from.value, to.value)
    sortBy.value = null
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
            <th v-for="c in COLUMNS" :key="c.key">
              <button type="button" class="sora-chain__sort" @click="sortByColumn(c.key)">
                {{ c.label }}
                <span v-if="sortBy === c.key">{{ sortDir === 'asc' ? '▲' : '▼' }}</span>
              </button>
            </th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="b in sortedBranches" :key="b.branch_id" data-testid="branch-row">
            <td>{{ b.name }}</td>
            <td v-for="c in COLUMNS" :key="c.key">
              {{ c.key === 'sessions' || c.key === 'items' ? b[c.key] : formatVnd(b[c.key]) }}
              <span v-if="marks.get(b.branch_id)?.high.has(c.key)" data-testid="mark-high" class="sora-chain__mark sora-chain__mark--high">Cao nhất</span>
              <span v-if="marks.get(b.branch_id)?.low.has(c.key)" data-testid="mark-low" class="sora-chain__mark sora-chain__mark--low">Thấp nhất</span>
            </td>
          </tr>
        </tbody>
        <tfoot v-if="branchCount > 0">
          <tr data-testid="chain-avg-row">
            <td>Trung bình/chi nhánh</td>
            <td v-for="c in COLUMNS" :key="c.key">
              {{ c.key === 'sessions' || c.key === 'items' ? avgPerBranch(c.key) : formatVnd(avgPerBranch(c.key)) }}
            </td>
          </tr>
        </tfoot>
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

  &__sort {
    background: none;
    border: none;
    font: inherit;
    font-weight: inherit;
    color: inherit;
    cursor: pointer;
    padding: 0;
  }

  &__mark {
    display: inline-block;
    margin-left: 0.25rem;
    font-size: 0.7rem;
    padding: 0.05rem 0.3rem;
    border-radius: 0.25rem;

    &--high {
      background: var(--primary, #16a34a);
      color: var(--primary-foreground, #fff);
    }

    &--low {
      background: var(--destructive, #dc2626);
      color: var(--destructive-foreground, #fff);
    }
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

    tfoot td {
      font-weight: 600;
      border-bottom: none;
    }
  }
}
</style>
