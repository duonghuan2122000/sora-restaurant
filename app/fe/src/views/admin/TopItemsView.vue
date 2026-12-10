<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Button } from '@/components/ui/button'
import { ApiError } from '@/lib/api'
import { fetchCategories, type Category } from '@/lib/categories'
import { formatVnd } from '@/lib/format'
import { defaultRange, validateRange } from '@/lib/revenue'
import { fetchTopItems, validateHours, type TopItem } from '@/lib/topItems'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const range = defaultRange()
const from = ref(range.from)
const to = ref(range.to)
const sort = ref<'best' | 'worst'>('best')
const by = ref<'qty' | 'revenue'>('qty')
const categoryId = ref<number | null>(null)
const hourFrom = ref(0)
const hourTo = ref(24)
const categories = ref<Category[]>([])
const items = ref<TopItem[] | null>(null)
const loading = ref(false)
const error = ref('')

async function load() {
  items.value = null
  error.value = ''
  if (branchId.value === null) return
  error.value = validateRange(from.value, to.value) || validateHours(hourFrom.value, hourTo.value)
  if (error.value) return
  loading.value = true
  try {
    items.value = await fetchTopItems(branchId.value, {
      from: from.value,
      to: to.value,
      sort: sort.value,
      by: by.value,
      categoryId: categoryId.value,
      hourFrom: hourFrom.value,
      hourTo: hourTo.value,
    })
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    loading.value = false
  }
}

watch([branchId, from, to, sort, by, categoryId, hourFrom, hourTo], load)
onMounted(async () => {
  // Không lấy được danh mục (vd. thiếu quyền) thì chỉ ẩn bộ lọc danh mục.
  fetchCategories()
    .then((c) => (categories.value = c))
    .catch(() => {})
  await load()
})
</script>

<template>
  <div class="sora-top-items">
    <p v-if="branchId === null" class="sora-top-items__state" data-testid="no-branch">
      Chọn chi nhánh ở thanh trên để xem top món.
    </p>

    <template v-else>
      <div class="sora-top-items__bar">
        <label>Từ <input v-model="from" type="date" data-testid="from" /></label>
        <label>Đến <input v-model="to" type="date" data-testid="to" /></label>
        <label>
          Xem
          <select v-model="sort" data-testid="sort">
            <option value="best">Bán chạy</option>
            <option value="worst">Bán ế</option>
          </select>
        </label>
        <label>
          Theo
          <select v-model="by" data-testid="by">
            <option value="qty">Số lượng</option>
            <option value="revenue">Doanh thu</option>
          </select>
        </label>
        <label v-if="categories.length">
          Danh mục
          <select v-model="categoryId" data-testid="category">
            <option :value="null">Tất cả</option>
            <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.name }}</option>
          </select>
        </label>
        <label>
          Giờ từ
          <input v-model.number="hourFrom" type="number" min="0" max="24" data-testid="hour-from" />
        </label>
        <label>
          đến
          <input v-model.number="hourTo" type="number" min="0" max="24" data-testid="hour-to" />
        </label>
      </div>

      <p v-if="loading" class="sora-top-items__state" role="status">Đang tải top món…</p>
      <div v-else-if="error" class="sora-top-items__state" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <p v-else-if="items && !items.length" class="sora-top-items__state" data-testid="empty">
        Chưa có dữ liệu trong khoảng đã chọn.
      </p>

      <div v-else-if="items" class="sora-top-items__scroll">
        <table class="sora-top-items__table">
          <thead>
            <tr>
              <th>#</th>
              <th>Món</th>
              <th>Số lượng</th>
              <th>Doanh thu</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="(it, i) in items" :key="it.item_id" data-testid="item-row">
              <td>{{ i + 1 }}</td>
              <td>{{ it.name }}</td>
              <td>{{ it.qty }}</td>
              <td>{{ formatVnd(it.revenue) }}</td>
            </tr>
          </tbody>
        </table>
      </div>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-top-items {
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

    input[type='number'] {
      width: 4rem;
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
      text-align: right;
      border-bottom: 1px solid var(--border);
    }

    th:nth-child(2),
    td:nth-child(2) {
      text-align: left;
    }
  }
}
</style>
