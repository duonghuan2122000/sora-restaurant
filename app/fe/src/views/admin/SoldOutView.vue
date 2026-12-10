<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { ApiError } from '@/lib/api'
import { fetchMenuItems, type MenuItem } from '@/lib/menuItems'
import { matchesQuery } from '@/lib/searchText'
import { fetchSoldOut, setSoldOut, soldOutSet } from '@/lib/soldOut'
import { Button } from '@/components/ui/button'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const items = ref<MenuItem[]>([])
const soldOut = ref<Set<number>>(new Set())
const query = ref('')
const reopenNextDay = ref(false)
const loading = ref(true)
const error = ref('')
const problem = ref('')
const busyId = ref<number | null>(null)

const generic = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'

const shown = computed(() => items.value.filter((i) => matchesQuery(i.name, query.value)))

async function load() {
  if (branchId.value === null) {
    loading.value = false
    return
  }
  loading.value = true
  error.value = ''
  try {
    const [list, out] = await Promise.all([fetchMenuItems(), fetchSoldOut(branchId.value)])
    items.value = list
    soldOut.value = soldOutSet(out)
  } catch (e) {
    error.value = generic(e)
  } finally {
    loading.value = false
  }
}

async function toggle(item: MenuItem) {
  if (branchId.value === null || busyId.value !== null) return
  busyId.value = item.id
  problem.value = ''
  try {
    const r = await setSoldOut(branchId.value, item.id, !soldOut.value.has(item.id), reopenNextDay.value)
    const next = new Set(soldOut.value)
    if (r.sold_out) next.add(item.id)
    else next.delete(item.id)
    soldOut.value = next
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
  <div class="sora-sold-out">
    <p v-if="branchId === null" class="sora-sold-out__state" data-testid="no-branch">
      Hãy chọn chi nhánh ở thanh trên để báo hết món.
    </p>
    <template v-else>
      <input
        v-model="query"
        type="search"
        class="sora-sold-out__search"
        placeholder="Tìm món…"
        aria-label="Tìm món"
        data-testid="search"
      />
      <label class="sora-sold-out__reopen">
        <input v-model="reopenNextDay" type="checkbox" data-testid="reopen" />
        Tự mở bán lại vào đầu ngày mai (món báo hết từ giờ)
      </label>
      <p v-if="problem" role="alert" data-testid="problem">{{ problem }}</p>

      <p v-if="loading" class="sora-sold-out__state" role="status">Đang tải menu…</p>
      <div v-else-if="error" class="sora-sold-out__state" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <p v-else-if="shown.length === 0" class="sora-sold-out__state" data-testid="empty">
        Không có món nào.
      </p>
      <ul v-else class="sora-sold-out__list">
        <li
          v-for="item in shown"
          :key="item.id"
          class="sora-sold-out__item"
          :class="{ 'sora-sold-out__item--out': soldOut.has(item.id) }"
          data-testid="item-row"
        >
          <span class="sora-sold-out__name">{{ item.name }}</span>
          <button
            type="button"
            role="switch"
            class="sora-sold-out__switch"
            :class="{ 'sora-sold-out__switch--out': soldOut.has(item.id) }"
            :aria-checked="soldOut.has(item.id)"
            :aria-label="`Tạm hết ${item.name}`"
            :disabled="busyId === item.id"
            data-testid="toggle"
            @click="toggle(item)"
          >
            {{ soldOut.has(item.id) ? 'Tạm hết' : 'Đang bán' }}
          </button>
        </li>
      </ul>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-sold-out {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__search {
    min-height: 2.75rem;
    padding: 0 0.75rem;
    border: 1px solid currentColor;
    border-radius: 0.375rem;
    background: transparent;
    color: inherit;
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

    &--out {
      border-width: 2px;
      border-color: #dc2626;
    }
  }

  &__name {
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  &__switch {
    flex-shrink: 0;
    min-height: 3rem;
    min-width: 7rem;
    padding: 0 1rem;
    border: 1px solid currentColor;
    border-radius: 999px;
    background: transparent;
    color: inherit;
    font-weight: 600;
    cursor: pointer;

    &--out {
      background: #dc2626;
      border-color: #dc2626;
      color: #fff;
    }

    &:disabled {
      cursor: wait;
      opacity: 0.6;
    }
  }
}
</style>
