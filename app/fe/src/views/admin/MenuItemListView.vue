<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useDragSort } from '@/lib/dragSort'
import { Button } from '@/components/ui/button'
import MenuItemFormDialog from '@/components/admin/MenuItemFormDialog.vue'
import PriceHistoryDialog from '@/components/admin/PriceHistoryDialog.vue'
import { ApiError } from '@/lib/api'
import { fetchCategories, type Category } from '@/lib/categories'
import {
  MENU_ITEM_STATUSES,
  duplicateMenuItem,
  fetchMenuItems,
  formatItemStatus,
  formatStation,
  reorderMenuItems,
  type MenuItem,
  type MenuItemStatus,
} from '@/lib/menuItems'
import { formatVnd } from '@/lib/format'

const categories = ref<Category[]>([])
const rows = ref<MenuItem[]>([])
const categoryId = ref<number | null>(null)
const status = ref<MenuItemStatus | null>(null)
const search = ref('')
const loading = ref(true)
const error = ref('')
const notice = ref('')
/** `null` = đóng; `{ item: null }` = thêm mới. */
const dialog = ref<{ item: MenuItem | null } | null>(null)
const history = ref<MenuItem | null>(null)
/** Chỉ áp dụng kết quả của yêu cầu mới nhất (tránh kết quả cũ ghi đè khi đổi lọc nhanh). */
let seq = 0

const generic = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'

async function load() {
  const mine = ++seq
  loading.value = true
  error.value = ''
  try {
    const list = await fetchMenuItems({
      category_id: categoryId.value,
      status: status.value,
      q: search.value,
    })
    if (mine === seq) rows.value = list
  } catch (e) {
    if (mine === seq) error.value = generic(e)
  } finally {
    if (mine === seq) loading.value = false
  }
}

function onSaved() {
  notice.value = dialog.value?.item === null ? 'Đã thêm món.' : 'Đã lưu thay đổi.'
  dialog.value = null
  void load()
}

const duplicating = ref<number | null>(null)

async function onDuplicate(item: MenuItem) {
  duplicating.value = item.id
  error.value = ''
  try {
    await duplicateMenuItem(item.id)
    notice.value = 'Đã nhân bản món.'
    await load()
  } catch (e) {
    error.value = generic(e)
  } finally {
    duplicating.value = null
  }
}

function clearFilters() {
  categoryId.value = null
  status.value = null
  search.value = ''
}

const categoryName = (id: number) => categories.value.find((c) => c.id === id)?.name ?? '—'

// Chỉ sắp xếp khi đang xem trọn một danh mục (API cần đủ danh sách món của danh mục).
const canReorder = computed(() => categoryId.value !== null && status.value === null && search.value.trim() === '')

async function commitOrder(next: MenuItem[], previous: MenuItem[]) {
  error.value = ''
  try {
    rows.value = await reorderMenuItems(categoryId.value!, next.map((i) => i.id))
  } catch (e) {
    rows.value = previous
    error.value = generic(e)
  }
}
const drag = useDragSort(rows, commitOrder)

watch([categoryId, status, search], () => void load())

onMounted(async () => {
  try {
    categories.value = await fetchCategories()
  } catch (e) {
    error.value = generic(e)
  }
  void load()
})
</script>

<template>
  <div class="sora-menu-items">
    <div class="sora-menu-items__bar">
      <Button data-testid="add-item" @click="dialog = { item: null }">Thêm món</Button>
      <p v-if="notice" role="status">{{ notice }}</p>
    </div>
    <form class="sora-menu-items__filters" role="search" @submit.prevent>
      <label class="sora-menu-items__field">
        <span>Danh mục</span>
        <select v-model="categoryId" data-testid="filter-category">
          <option :value="null">Tất cả danh mục</option>
          <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.name }}</option>
        </select>
      </label>
      <label class="sora-menu-items__field">
        <span>Trạng thái</span>
        <select v-model="status" data-testid="filter-status">
          <option :value="null">Tất cả trạng thái</option>
          <option v-for="s in MENU_ITEM_STATUSES" :key="s" :value="s">
            {{ formatItemStatus(s) }}
          </option>
        </select>
      </label>
      <label class="sora-menu-items__field sora-menu-items__field--search">
        <span>Tìm theo tên</span>
        <input v-model="search" type="search" placeholder="Ví dụ: phở" data-testid="filter-search" />
      </label>
    </form>

    <p v-if="loading" class="sora-menu-items__state" role="status">Đang tải món…</p>
    <div v-else-if="error" class="sora-menu-items__state" role="alert">
      <p>{{ error }}</p>
      <Button variant="outline" @click="load">Thử lại</Button>
    </div>
    <div v-else-if="rows.length === 0" class="sora-menu-items__state" data-testid="empty">
      <template v-if="categoryId !== null || status !== null || search.trim() !== ''">
        <p>Không có món nào khớp bộ lọc.</p>
        <Button variant="outline" @click="clearFilters">Xóa bộ lọc</Button>
      </template>
      <p v-else>Chưa có món nào.</p>
    </div>

    <ul v-else class="sora-menu-items__list">
      <li v-for="item in rows" :key="item.id" class="sora-menu-items__item" :data-sort-id="item.id" data-testid="item-row">
        <template v-if="canReorder"><button
            type="button"
            class="sora-menu-items__handle"
            :aria-label="`Kéo để sắp xếp món ${item.name}`"
            data-testid="drag-handle"
            @pointerdown="drag.onDown($event, item.id)"
            @pointermove="drag.onMove"
            @pointerup="drag.onUp"
            @pointercancel="drag.onUp"
            @keydown="drag.onKey($event, item.id)"
          >⠿</button></template>
        <div class="sora-menu-items__main">
          <span class="sora-menu-items__name">{{ item.name }}</span>
          <span class="sora-menu-items__meta">{{ categoryName(item.category_id) }} · {{ formatStation(item.station) }}</span>
        </div>
        <div class="sora-menu-items__side">
          <span class="sora-menu-items__price">
            <s v-if="item.compare_price !== null" class="sora-menu-items__compare">{{ formatVnd(item.compare_price) }}</s>
            {{ formatVnd(item.price) }}
          </span>
          <span class="sora-menu-items__status" :data-status="item.status">{{ formatItemStatus(item.status) }}</span>
          <Button variant="outline" size="sm" data-testid="edit-item" @click="dialog = { item }">Sửa</Button>
          <Button variant="outline" size="sm" data-testid="price-history" @click="history = item">Lịch sử giá</Button>
          <Button
            variant="outline"
            size="sm"
            data-testid="duplicate-item"
            :disabled="duplicating === item.id"
            @click="onDuplicate(item)"
          >
            Nhân bản
          </Button>
        </div>
      </li>
    </ul>

    <PriceHistoryDialog v-if="history" :item-id="history.id" :item-name="history.name" @close="history = null" />

    <MenuItemFormDialog
      v-if="dialog"
      :item="dialog.item"
      :categories="categories"
      @saved="onSaved"
      @close="dialog = null"
    />
  </div>
</template>

<style scoped lang="scss">
.sora-menu-items {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__bar {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  &__filters {
    display: grid;
    grid-template-columns: 1fr;
    gap: 0.75rem;

    @media (min-width: 768px) {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }

  &__field {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    font-size: 0.875rem;

    select,
    input {
      min-height: 2.5rem;
      padding: 0.375rem 0.625rem;
      border: 1px solid currentColor;
      border-radius: 0.375rem;
      background: transparent;
      color: inherit;
    }
  }

  &__state {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.5rem;
  }

  &__list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  &__item {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.75rem;
    border: 1px solid currentColor;
    border-radius: 0.5rem;
  }


  &__handle {
    flex: none;
    min-width: 2.75rem;
    min-height: 2.75rem;
    touch-action: none;
    cursor: grab;
    border: 0;
    background: transparent;
    color: inherit;
    font-size: 1.25rem;
  }

  &__main,
  &__side {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    min-width: 0;
  }

  &__side {
    align-items: flex-end;
    text-align: right;
  }

  &__name {
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  &__meta {
    font-size: 0.8125rem;
    opacity: 0.75;
  }

  &__compare {
    opacity: 0.6;
    margin-right: 0.375rem;
  }

  &__status {
    font-size: 0.8125rem;
  }
}
</style>
