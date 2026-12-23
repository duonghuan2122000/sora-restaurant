<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Button } from '@/components/ui/button'
import MenuItemFormDialog from '@/components/admin/MenuItemFormDialog.vue'
import { ApiError } from '@/lib/api'
import { fetchCategories, type Category } from '@/lib/categories'
import { formatVnd } from '@/lib/format'
import { fetchOwnItems, submitOwnItem, type OwnItem } from '@/lib/ownItems'
import { useAuthStore } from '@/stores/auth'

const STATUS: Record<OwnItem['approval_status'], string> = {
  draft: 'Nháp',
  pending: 'Chờ duyệt',
  approved: 'Đã duyệt',
  rejected: 'Từ chối',
}

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const items = ref<OwnItem[]>([])
const categories = ref<Category[]>([])
const loading = ref(false)
const error = ref('')
const problem = ref('')
const busy = ref(false)
/** `null` = đóng; `{ item: null }` = thêm mới. */
const dialog = ref<{ item: OwnItem | null } | null>(null)
// Chỉ nhận kết quả của lần gọi mới nhất.
let seq = 0

const message = (e: unknown) =>
  e instanceof ApiError
    ? (Object.values(e.errors)[0]?.[0] ?? e.message)
    : 'Đã có lỗi xảy ra, vui lòng thử lại.'
const categoryName = (id: number) => categories.value.find((c) => c.id === id)?.name ?? ''
const editable = (i: OwnItem) => i.approval_status === 'draft' || i.approval_status === 'rejected'

async function load() {
  const mine = ++seq
  error.value = ''
  loading.value = false
  if (branchId.value === null) return
  loading.value = true
  try {
    const [list, cats] = await Promise.all([fetchOwnItems(branchId.value), fetchCategories()])
    if (mine !== seq) return
    items.value = list
    categories.value = cats
  } catch (e) {
    if (mine === seq) error.value = message(e)
  } finally {
    if (mine === seq) loading.value = false
  }
}

async function submit(item: OwnItem) {
  if (branchId.value === null || busy.value) return
  busy.value = true
  problem.value = ''
  try {
    await submitOwnItem(branchId.value, item.id)
    await load()
  } catch (e) {
    problem.value = `${item.name}: ${message(e)}`
    // 409: trạng thái đã đổi ở nơi khác → tải lại.
    if (e instanceof ApiError && e.status === 409) await load()
  } finally {
    busy.value = false
  }
}

function onSaved() {
  dialog.value = null
  problem.value = ''
  void load()
}

watch(
  branchId,
  () => {
    dialog.value = null
    problem.value = ''
    items.value = []
    void load()
  },
  { immediate: true },
)
</script>

<template>
  <div class="sora-own-items">
    <p v-if="branchId === null" class="sora-own-items__state" data-testid="no-branch">
      Chọn chi nhánh ở thanh trên để xem món riêng.
    </p>
    <template v-else>
      <div>
        <Button :disabled="loading || !!error" data-testid="add" @click="dialog = { item: null }">
          Thêm món riêng
        </Button>
      </div>
      <p v-if="problem" class="sora-own-items__problem" role="alert">{{ problem }}</p>

      <p v-if="loading && !items.length" class="sora-own-items__state" role="status">Đang tải…</p>
      <div v-else-if="error" class="sora-own-items__state" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <p v-else-if="!items.length" class="sora-own-items__state" data-testid="empty">
        Chi nhánh chưa có món riêng nào.
      </p>

      <ul v-else class="sora-own-items__list">
        <li v-for="i in items" :key="i.id" class="sora-own-items__item" data-testid="own-item">
          <div class="sora-own-items__info">
            <strong>{{ i.name }}</strong>
            <span class="sora-own-items__meta">
              {{ categoryName(i.category_id) }} · {{ formatVnd(i.price) }}
            </span>
            <span
              class="sora-own-items__status"
              :class="`sora-own-items__status--${i.approval_status}`"
            >
              {{ STATUS[i.approval_status] }}
            </span>
            <p v-if="i.reject_reason" class="sora-own-items__reason">
              Lý do từ chối: {{ i.reject_reason }}
            </p>
          </div>
          <div v-if="editable(i)" class="sora-own-items__actions">
            <Button variant="outline" size="sm" :disabled="busy" @click="dialog = { item: i }">
              Sửa
            </Button>
            <Button size="sm" :disabled="busy" @click="submit(i)">
              {{ i.approval_status === 'rejected' ? 'Gửi lại' : 'Gửi duyệt' }}
            </Button>
          </div>
        </li>
      </ul>

      <MenuItemFormDialog
        v-if="dialog"
        :item="dialog.item"
        :categories="categories"
        :own-branch-id="branchId"
        @saved="onSaved"
        @close="dialog = null"
      />
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-own-items {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__state {
    padding: 1.5rem 0;
    text-align: center;
    color: var(--muted-foreground);
  }

  &__problem,
  &__reason {
    margin: 0;
    color: var(--destructive, #dc2626);
    font-size: 0.875rem;
  }

  &__list {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  &__item {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    padding: 0.75rem 1rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
  }

  &__info {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.25rem;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  &__meta {
    color: var(--muted-foreground);
    font-size: 0.875rem;
  }

  &__status {
    padding: 0.125rem 0.5rem;
    border: 1px solid var(--border);
    border-radius: 999px;
    font-size: 0.75rem;

    &--rejected {
      border-color: var(--destructive, #dc2626);
      color: var(--destructive, #dc2626);
    }
  }

  &__actions {
    display: flex;
    gap: 0.5rem;
  }
}
</style>
