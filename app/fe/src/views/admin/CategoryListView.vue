<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useDragSort } from '@/lib/dragSort'
import { Button } from '@/components/ui/button'
import CategoryFormDialog from '@/components/admin/CategoryFormDialog.vue'
import { ApiError } from '@/lib/api'
import {
  deleteCategory,
  fetchCategories,
  formatTimeRange,
  reorderCategories,
  setCategoryVisible,
  type Category,
} from '@/lib/categories'

const rows = ref<Category[]>([])
const loading = ref(true)
const error = ref('')
const notice = ref('')
const problem = ref('')
/** `null` = đóng; `{ category: null }` = thêm mới. */
const dialog = ref<{ category: Category | null } | null>(null)
const confirming = ref<Category | null>(null)
const busyId = ref<number | null>(null)

const generic = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'

async function load() {
  loading.value = true
  error.value = ''
  try {
    rows.value = await fetchCategories()
  } catch (e) {
    error.value = generic(e)
  } finally {
    loading.value = false
  }
}

async function reload() {
  try {
    rows.value = await fetchCategories()
  } catch (e) {
    problem.value = generic(e)
  }
}

function onSaved() {
  const created = dialog.value?.category === null
  dialog.value = null
  problem.value = ''
  notice.value = created ? 'Đã thêm danh mục.' : 'Đã lưu thay đổi.'
  void reload()
}

async function toggleVisible(c: Category) {
  if (busyId.value !== null) return
  busyId.value = c.id
  notice.value = ''
  problem.value = ''
  try {
    const updated = await setCategoryVisible(c.id, !c.visible)
    rows.value = rows.value.map((r) => (r.id === c.id ? updated : r))
  } catch (e) {
    problem.value = generic(e)
    if (e instanceof ApiError && e.status === 404) void reload()
  } finally {
    busyId.value = null
  }
}

async function confirmDelete() {
  const c = confirming.value
  if (!c || busyId.value !== null) return
  busyId.value = c.id
  notice.value = ''
  problem.value = ''
  try {
    await deleteCategory(c.id)
    notice.value = 'Đã xóa danh mục.'
    rows.value = rows.value.filter((r) => r.id !== c.id)
  } catch (e) {
    if (e instanceof ApiError && e.code === 'category_not_empty') {
      problem.value = 'Danh mục còn món, hãy chuyển hoặc xóa món trước.'
    } else {
      problem.value = generic(e)
      if (e instanceof ApiError && e.status === 404) void reload()
    }
  } finally {
    busyId.value = null
    confirming.value = null
  }
}

async function commitOrder(next: Category[], previous: Category[]) {
  problem.value = ''
  try {
    rows.value = await reorderCategories(next.map((c) => c.id))
  } catch (e) {
    rows.value = previous
    problem.value = generic(e)
  }
}
const drag = useDragSort(rows, commitOrder)

onMounted(load)
</script>

<template>
  <div class="sora-category-list">
    <div class="sora-category-list__bar">
      <Button @click="dialog = { category: null }">Thêm danh mục</Button>
      <p v-if="notice" class="sora-category-list__notice" role="status">{{ notice }}</p>
    </div>
    <p v-if="problem" class="sora-category-list__problem" role="alert">{{ problem }}</p>

    <p v-if="loading" class="sora-category-list__state" role="status">Đang tải danh mục…</p>
    <div v-else-if="error" class="sora-category-list__state" role="alert">
      <p>{{ error }}</p>
      <Button variant="outline" @click="load">Thử lại</Button>
    </div>
    <div v-else-if="rows.length === 0" class="sora-category-list__state" data-testid="empty">
      <p>Chưa có danh mục nào.</p>
    </div>

    <ul v-else class="sora-category-list__items">
      <li
        v-for="c in rows"
        :key="c.id"
        class="sora-category-list__item"
        :class="{ 'sora-category-list__item--hidden': !c.visible }"
        :data-sort-id="c.id"
        data-testid="category-row"
      >
        <button
            type="button"
            class="sora-category-list__handle"
            :aria-label="`Kéo để sắp xếp danh mục ${c.name}`"
            data-testid="drag-handle"
            @pointerdown="drag.onDown($event, c.id)"
            @pointermove="drag.onMove"
            @pointerup="drag.onUp"
            @pointercancel="drag.onUp"
            @keydown="drag.onKey($event, c.id)"
          >⠿</button>
        <div class="sora-category-list__main">
          <strong class="sora-category-list__name">{{ c.name }}</strong>
          <span v-if="!c.visible" class="sora-category-list__badge">Đang ẩn</span>
        </div>
        <p class="sora-category-list__meta">{{ formatTimeRange(c) ?? 'Cả ngày' }}</p>
        <div class="sora-category-list__actions">
          <Button
            variant="outline"
            size="sm"
            :disabled="busyId !== null"
            @click="toggleVisible(c)"
          >
            {{ c.visible ? 'Ẩn' : 'Hiện' }}
          </Button>
          <Button variant="outline" size="sm" @click="dialog = { category: c }">Sửa</Button>
          <Button variant="outline" size="sm" :disabled="busyId !== null" @click="confirming = c">
            Xóa
          </Button>
        </div>
      </li>
    </ul>

    <CategoryFormDialog
      v-if="dialog"
      :category="dialog.category"
      @saved="onSaved"
      @close="dialog = null"
    />

    <div v-if="confirming" class="sora-category-list__backdrop" @keydown.esc="confirming = null">
      <div class="sora-category-list__confirm" role="alertdialog" aria-modal="true">
        <p>Xóa danh mục "{{ confirming.name }}"? Danh mục còn món sẽ không xóa được.</p>
        <div class="sora-category-list__actions">
          <Button variant="outline" @click="confirming = null">Hủy</Button>
          <Button variant="destructive" :disabled="busyId !== null" @click="confirmDelete">
            Xóa
          </Button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped lang="scss">
.sora-category-list {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__bar {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  &__notice {
    margin: 0;
    color: var(--muted-foreground);
    font-size: 0.875rem;
  }

  &__problem {
    margin: 0;
    color: var(--destructive, #dc2626);
    font-size: 0.875rem;
  }

  &__state {
    padding: 1.5rem 0;
    text-align: center;
    color: var(--muted-foreground);
  }

  &__items {
    display: grid;
    gap: 0.75rem;
    margin: 0;
    padding: 0;
    list-style: none;

    @media (min-width: 1024px) {
      grid-template-columns: repeat(2, 1fr);
    }
  }

  &__item {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.25rem;
    padding: 0.75rem 1rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);

    &--hidden {
      opacity: 0.75;
    }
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

  &__main {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }

  &__badge {
    font-size: 0.75rem;
    padding: 0.125rem 0.5rem;
    border-radius: 999px;
    background: var(--muted);
  }

  &__meta {
    margin: 0;
    font-size: 0.875rem;
    color: var(--muted-foreground);
  }

  &__actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  &__backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 1rem;
    background: rgb(0 0 0 / 0.5);
  }

  &__confirm {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    width: 100%;
    max-width: 24rem;
    padding: 1rem;
    border-radius: var(--radius-lg);
    background: var(--background);
    color: var(--foreground);

    p {
      margin: 0;
    }
  }
}
</style>
