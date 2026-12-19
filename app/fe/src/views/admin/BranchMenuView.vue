<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { ApiError } from '@/lib/api'
import {
  enabledMap,
  fetchItemHours,
  fetchItemOverrides,
  fetchItemPrices,
  hourMap,
  priceMap,
  resetItemHours,
  resetItemPrice,
  setItemEnabled,
  setItemHours,
  setItemPrice,
  validateItemHours,
  type TimeWindow,
} from '@/lib/branchMenu'
import { fetchCategories, type Category } from '@/lib/categories'
import { fetchMenuItems, formatItemStatus, type MenuItem } from '@/lib/menuItems'
import { formatTimeRange, formatVnd } from '@/lib/format'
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
const prices = ref<Record<number, number>>({})
const editingId = ref<number | null>(null)
const draft = ref('')
const draftError = ref('')
const hours = ref<Record<number, TimeWindow>>({})
const hoursEditId = ref<number | null>(null)
const draftFrom = ref('')
const draftTo = ref('')
const hoursError = ref('')

const ownHours = (id: number): TimeWindow | undefined => hours.value[id]
const baseWindow = (item: MenuItem): TimeWindow | null =>
  item.time_from && item.time_to ? { from: item.time_from, to: item.time_to } : null
const effectiveWindow = (item: MenuItem): TimeWindow | null => ownHours(item.id) ?? baseWindow(item)
const windowLabel = (w: TimeWindow | null) => (w ? formatTimeRange(w.from, w.to) : 'Cả ngày')

function startEditHours(item: MenuItem) {
  hoursEditId.value = item.id
  const w = effectiveWindow(item)
  draftFrom.value = w?.from ?? ''
  draftTo.value = w?.to ?? ''
  hoursError.value = ''
}

async function saveHours(item: MenuItem) {
  if (branchId.value === null || busyId.value !== null) return
  const msg = validateItemHours(draftFrom.value, draftTo.value)
  if (msg) {
    hoursError.value = msg
    return
  }
  busyId.value = item.id
  problem.value = ''
  try {
    const h = await setItemHours(branchId.value, item.id, draftFrom.value, draftTo.value)
    hours.value = { ...hours.value, [item.id]: { from: h.time_from as string, to: h.time_to as string } }
    hoursEditId.value = null
  } catch (e) {
    hoursError.value = generic(e)
  } finally {
    busyId.value = null
  }
}

async function resetHours(item: MenuItem) {
  if (branchId.value === null || busyId.value !== null) return
  busyId.value = item.id
  problem.value = ''
  try {
    await resetItemHours(branchId.value, item.id)
    hours.value = Object.fromEntries(
      Object.entries(hours.value).filter(([id]) => Number(id) !== item.id),
    )
    hoursEditId.value = null
  } catch (e) {
    problem.value = generic(e)
  } finally {
    busyId.value = null
  }
}

const hasOwn = (id: number) => prices.value[id] !== undefined
const effective = (item: MenuItem) => prices.value[item.id] ?? item.price

function startEdit(item: MenuItem) {
  editingId.value = item.id
  draft.value = String(effective(item))
  draftError.value = ''
}

async function savePrice(item: MenuItem) {
  if (branchId.value === null || busyId.value !== null) return
  const n = Number(draft.value)
  if (draft.value.trim() === '' || !Number.isInteger(n) || n < 0) {
    draftError.value = 'Giá phải là số nguyên không âm.'
    return
  }
  busyId.value = item.id
  problem.value = ''
  try {
    const p = await setItemPrice(branchId.value, item.id, n)
    prices.value = { ...prices.value, [item.id]: p.price as number }
    editingId.value = null
  } catch (e) {
    draftError.value = generic(e)
  } finally {
    busyId.value = null
  }
}

async function resetPrice(item: MenuItem) {
  if (branchId.value === null || busyId.value !== null) return
  busyId.value = item.id
  problem.value = ''
  try {
    await resetItemPrice(branchId.value, item.id)
    prices.value = Object.fromEntries(
      Object.entries(prices.value).filter(([id]) => Number(id) !== item.id),
    )
    editingId.value = null
  } catch (e) {
    problem.value = generic(e)
  } finally {
    busyId.value = null
  }
}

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
    const [cats, list, overrides, ownPrices, ownHours] = await Promise.all([
      fetchCategories(),
      fetchMenuItems(),
      fetchItemOverrides(branchId.value),
      fetchItemPrices(branchId.value),
      fetchItemHours(branchId.value),
    ])
    categories.value = cats
    items.value = list
    enabled.value = enabledMap(overrides)
    prices.value = priceMap(ownPrices)
    hours.value = hourMap(ownHours)
    editingId.value = null
    hoursEditId.value = null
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
              {{ categoryName(item.category_id) }} · {{ formatVnd(effective(item)) }} ·
              {{ formatItemStatus(item.status) }}
            </span>
            <span v-if="hasOwn(item.id)" class="sora-branch-menu__badge" data-testid="own-price">
              Giá riêng (giá chung {{ formatVnd(item.price) }})
            </span>
            <form
              v-if="editingId === item.id"
              class="sora-branch-menu__edit"
              @submit.prevent="savePrice(item)"
            >
              <input v-model="draft" inputmode="numeric" aria-label="Giá riêng (VNĐ)" data-testid="price-input" />
              <Button type="submit" size="sm" :disabled="busyId === item.id" data-testid="price-save">Lưu</Button>
              <Button type="button" size="sm" variant="outline" @click="editingId = null">Hủy</Button>
              <span v-if="draftError" role="alert" data-testid="price-error">{{ draftError }}</span>
            </form>
            <span v-else class="sora-branch-menu__actions">
              <Button type="button" size="sm" variant="outline" data-testid="price-edit" @click="startEdit(item)">
                Đặt giá riêng
              </Button>
              <Button
                v-if="hasOwn(item.id)"
                type="button"
                size="sm"
                variant="outline"
                :disabled="busyId === item.id"
                data-testid="price-reset"
                @click="resetPrice(item)"
              >
                Trở về giá chung
              </Button>
            </span>
            <span class="sora-branch-menu__meta" data-testid="effective-hours">
              Khung giờ: {{ windowLabel(effectiveWindow(item)) }}
            </span>
            <span v-if="ownHours(item.id)" class="sora-branch-menu__badge" data-testid="own-hours">
              Khung giờ riêng (chung: {{ windowLabel(baseWindow(item)) }})
            </span>
            <form
              v-if="hoursEditId === item.id"
              class="sora-branch-menu__edit"
              @submit.prevent="saveHours(item)"
            >
              <input
                v-model="draftFrom"
                type="time"
                aria-label="Giờ bắt đầu"
                data-testid="hours-from"
              />
              <input v-model="draftTo" type="time" aria-label="Giờ kết thúc" data-testid="hours-to" />
              <Button type="submit" size="sm" :disabled="busyId === item.id" data-testid="hours-save">Lưu</Button>
              <Button type="button" size="sm" variant="outline" @click="hoursEditId = null">Hủy</Button>
              <span v-if="hoursError" role="alert" data-testid="hours-error">{{ hoursError }}</span>
            </form>
            <span v-else class="sora-branch-menu__actions">
              <Button
                type="button"
                size="sm"
                variant="outline"
                data-testid="hours-edit"
                @click="startEditHours(item)"
              >
                Đặt khung giờ riêng
              </Button>
              <Button
                v-if="ownHours(item.id)"
                type="button"
                size="sm"
                variant="outline"
                :disabled="busyId === item.id"
                data-testid="hours-reset"
                @click="resetHours(item)"
              >
                Trở về khung giờ chung
              </Button>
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

  &__badge {
    font-size: 0.75rem;
    font-weight: 600;
  }

  &__edit,
  &__actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }

  &__edit input {
    min-height: 2rem;
    width: 8rem;
    padding: 0 0.5rem;
    border: 1px solid currentColor;
    border-radius: 0.375rem;
    background: transparent;
    color: inherit;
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
