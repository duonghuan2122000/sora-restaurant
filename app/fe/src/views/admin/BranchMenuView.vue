<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { ApiError } from '@/lib/api'
import { enabledMap, fetchItemOverrides, setItemEnabled } from '@/lib/branchMenu'
import { fetchCategories, type Category } from '@/lib/categories'
import { fetchMenuItems, formatItemStatus, type MenuItem } from '@/lib/menuItems'
import { formatVnd } from '@/lib/format'
import { Button } from '@/components/ui/button'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const categories = ref<Category[]>([])
const items = ref<MenuItem[]>([])
const enabled = ref<Record<number, boolean>>({})
const categoryId = ref<number | null>(null)
const loading = ref(true)
const error = ref('')
const problem = ref('')
const busyId = ref<number | null>(null)

const generic = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'

const isOn = (id: number) => enabled.value[id] !== false
const categoryName = (id: number) => categories.value.find((c) => c.id === id)?.name ?? '—'
const shown = computed(() =>
  categoryId.value === null ? items.value : items.value.filter((i) => i.category_id === categoryId.value),
)

async function load() {
  if (branchId.value === null) {
    loading.value = false
    return
  }
  loading.value = true
  error.value = ''
  try {
    const [cats, list, overrides] = await Promise.all([
      fetchCategories(),
      fetchMenuItems(),
      fetchItemOverrides(branchId.value),
    ])
    categories.value = cats
    items.value = list
    enabled.value = enabledMap(overrides)
  } catch (e) {
    error.value = generic(e)
  } finally {
    loading.value = false
  }
}

async function toggle(item: MenuItem) {
  if (branchId.value === null || busyId.value !== null) return
  const next = !isOn(item.id)
  busyId.value = item.id
  problem.value = ''
  try {
    const o = await setItemEnabled(branchId.value, item.id, next)
    enabled.value = { ...enabled.value, [item.id]: o.enabled }
  } catch (e) {
    problem.value = generic(e) // giữ nguyên trạng thái cũ
  } finally {
    busyId.value = null
  }
}

watch(branchId, () => void load())
onMounted(load)
</script>

<template>
  <div class="sora-branch-menu">
    <p v-if="branchId === null" class="sora-branch-menu__state" data-testid="no-branch">
      Hãy chọn chi nhánh ở thanh trên để quản lý menu.
    </p>
    <template v-else>
      <label class="sora-branch-menu__field">
        <span>Danh mục</span>
        <select v-model="categoryId" data-testid="filter-category">
          <option :value="null">Tất cả danh mục</option>
          <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.name }}</option>
        </select>
      </label>
      <p v-if="problem" role="alert">{{ problem }}</p>

      <p v-if="loading" class="sora-branch-menu__state" role="status">Đang tải menu…</p>
      <div v-else-if="error" class="sora-branch-menu__state" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <p v-else-if="shown.length === 0" class="sora-branch-menu__state" data-testid="empty">
        Chưa có món nào.
      </p>
      <ul v-else class="sora-branch-menu__list">
        <li v-for="item in shown" :key="item.id" class="sora-branch-menu__item" data-testid="item-row">
          <div class="sora-branch-menu__main">
            <span class="sora-branch-menu__name">{{ item.name }}</span>
            <span class="sora-branch-menu__meta">
              {{ categoryName(item.category_id) }} · {{ formatVnd(item.price) }} ·
              {{ formatItemStatus(item.status) }}
            </span>
          </div>
          <button
            type="button"
            role="switch"
            class="sora-branch-menu__switch"
            :class="{ 'sora-branch-menu__switch--on': isOn(item.id) }"
            :aria-checked="isOn(item.id)"
            :aria-label="`Bán ${item.name} tại chi nhánh`"
            :disabled="busyId === item.id"
            data-testid="toggle"
            @click="toggle(item)"
          >
            {{ isOn(item.id) ? 'Đang bán' : 'Đã tắt' }}
          </button>
        </li>
      </ul>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-branch-menu {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__field {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    font-size: 0.875rem;
    max-width: 20rem;

    select {
      min-height: 2.5rem;
      padding: 0.375rem 0.625rem;
      border: 1px solid currentColor;
      border-radius: 0.375rem;
      background: transparent;
      color: inherit;
    }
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
    align-items: center;
    gap: 1rem;
    padding: 0.75rem;
    border: 1px solid currentColor;
    border-radius: 0.5rem;
  }

  &__main {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    min-width: 0;
  }

  &__name {
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  &__meta {
    font-size: 0.8125rem;
    opacity: 0.75;
  }

  &__switch {
    min-height: 2.5rem;
    min-width: 6rem;
    padding: 0 0.75rem;
    border: 1px solid currentColor;
    border-radius: 999px;
    background: transparent;
    color: inherit;
    cursor: pointer;
    opacity: 0.6;

    &--on {
      opacity: 1;
      font-weight: 600;
    }

    &:disabled {
      cursor: wait;
    }
  }
}
</style>
