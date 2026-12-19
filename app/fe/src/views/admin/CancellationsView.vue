<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Button } from '@/components/ui/button'
import { ApiError } from '@/lib/api'
import { fetchCancellations, type CancellationReport } from '@/lib/cancellations'
import { formatVnd } from '@/lib/format'
import { defaultRange, validateRange } from '@/lib/revenue'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const range = defaultRange()
const from = ref(range.from)
const to = ref(range.to)
const page = ref(1)
const report = ref<CancellationReport | null>(null)
const loading = ref(false)
const error = ref('')
// Chỉ nhận kết quả của lần gọi mới nhất.
let seq = 0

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
    const res = await fetchCancellations(branchId.value, {
      from: from.value,
      to: to.value,
      page: page.value,
    })
    if (mine === seq) report.value = res
  } catch (e) {
    if (mine === seq) {
      error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
    }
  } finally {
    if (mine === seq) loading.value = false
  }
}

// Đổi bộ lọc hoặc chi nhánh thì về trang 1 trước khi tải (một lần gọi).
watch([branchId, from, to, page], (now, before) => {
  const filterChanged = [0, 1, 2].some((i) => now[i] !== before[i])
  if (filterChanged && page.value !== 1) page.value = 1
  else load()
})
load()
</script>

<template>
  <div class="sora-cancellations">
    <p v-if="branchId === null" class="sora-cancellations__state" data-testid="no-branch">
      Chọn chi nhánh ở thanh trên để xem báo cáo hủy món.
    </p>

    <template v-else>
      <div class="sora-cancellations__bar">
        <label>Từ <input v-model="from" type="date" data-testid="from" /></label>
        <label>Đến <input v-model="to" type="date" data-testid="to" /></label>
      </div>

      <p v-if="loading" class="sora-cancellations__state" role="status">Đang tải báo cáo…</p>
      <div v-else-if="error" class="sora-cancellations__state" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <template v-else-if="report">
        <p data-testid="totals">
          {{ report.branch_name }}: {{ report.lines }} lượt hủy, {{ report.qty }} phần, giá trị
          <strong>{{ formatVnd(report.value) }}</strong>
        </p>
        <p v-if="!report.items.length" class="sora-cancellations__state" data-testid="empty">
          Không có món bị hủy trong khoảng đã chọn.
        </p>
        <div v-else class="sora-cancellations__scroll">
          <table class="sora-cancellations__table">
            <thead>
              <tr>
                <th>Lúc hủy</th>
                <th>Món</th>
                <th>Bàn</th>
                <th>Người hủy</th>
                <th>Lý do</th>
                <th class="sora-cancellations__num">SL</th>
                <th class="sora-cancellations__num">Giá trị</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="it in report.items" :key="it.id" data-testid="cancel-row">
                <td>{{ it.cancelled_at }}</td>
                <td>
                  {{ it.item_name }}
                  <small v-if="it.cooked" class="sora-cancellations__cooked">đã xuống bếp</small>
                </td>
                <td>{{ it.table_name }}</td>
                <!-- Không có nhân viên = khách tự hủy (H-08) hoặc dữ liệu cũ không ghi người hủy. -->
                <td>
                  {{ it.cancelled_by ?? (it.reason === 'Khách tự hủy' ? 'Khách' : 'Không rõ') }}
                </td>
                <td>{{ it.reason ?? '—' }}</td>
                <td class="sora-cancellations__num">{{ it.qty }}</td>
                <td class="sora-cancellations__num">{{ formatVnd(it.value) }}</td>
              </tr>
            </tbody>
          </table>
        </div>
        <div v-if="report.last_page > 1" class="sora-cancellations__pager">
          <Button variant="outline" :disabled="page <= 1" data-testid="prev" @click="page--">
            Trước
          </Button>
          <span>Trang {{ report.page }}/{{ report.last_page }}</span>
          <Button
            variant="outline"
            :disabled="page >= report.last_page"
            data-testid="next"
            @click="page++"
          >
            Sau
          </Button>
        </div>
      </template>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-cancellations {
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
      text-align: left;
      border-bottom: 1px solid var(--border);
    }
  }

  &__table &__num {
    text-align: right;
  }

  &__cooked {
    margin-left: 0.25rem;
    color: var(--muted-foreground);
  }

  &__pager {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
  }
}
</style>
