<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { ApiError } from '@/lib/api'
import { formatVnd } from '@/lib/format'
import { fetchTableMap, sittingText, STATE_LABEL, tableState, type MapArea } from '@/lib/tableMap'
import { Button } from '@/components/ui/button'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)
const areas = ref<MapArea[]>([])
const loading = ref(true)
const error = ref('')

async function load() {
  if (branchId.value === null) {
    loading.value = false
    return
  }
  loading.value = true
  error.value = ''
  try {
    areas.value = await fetchTableMap(branchId.value)
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    loading.value = false
  }
}

watch(branchId, () => void load())
onMounted(load)
</script>

<template>
  <div class="sora-map">
    <p v-if="branchId === null" data-testid="no-branch">Hãy chọn chi nhánh ở thanh trên.</p>
    <template v-else>
      <ul class="sora-map__legend">
        <li v-for="(label, k) in STATE_LABEL" :key="k" :class="`sora-map__tag sora-map__tag--${k}`">{{ label }}</li>
      </ul>
      <p v-if="loading" role="status">Đang tải…</p>
      <div v-else-if="error" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <p v-else-if="areas.length === 0" data-testid="empty">Chi nhánh chưa có khu vực nào.</p>
      <section v-for="a in areas" v-else :key="a.id" class="sora-map__area" data-testid="area">
        <h2>{{ a.name }}</h2>
        <p v-if="a.tables.length === 0">Khu vực chưa có bàn.</p>
        <ul class="sora-map__grid">
          <li
            v-for="t in a.tables"
            :key="t.id"
            :class="`sora-map__table sora-map__table--${tableState(t)}`"
            :data-state="tableState(t)"
            data-testid="table"
          >
            <strong>{{ t.name }}</strong>
            <span>{{ STATE_LABEL[tableState(t)] }}</span>
            <template v-if="t.status === 'occupied'">
              <span>{{ sittingText(t.opened_at) }}</span>
              <span>{{ formatVnd(t.items_total) }}</span>
            </template>
          </li>
        </ul>
      </section>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-map {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__legend {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  &__tag,
  &__table {
    border-radius: 0.5rem;
    border: 1px solid currentColor;

    &--free {
      background: #e5e7eb;
      color: #111827;
    }
    &--occupied {
      background: #bbf7d0;
      color: #14532d;
    }
    &--pending {
      background: #fde68a;
      color: #78350f;
    }
    &--call {
      background: #fecaca;
      color: #7f1d1d;
    }
  }

  &__tag {
    padding: 0.125rem 0.5rem;
    font-size: 0.875rem;
  }

  &__grid {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 0.5rem;
    grid-template-columns: repeat(auto-fill, minmax(8rem, 1fr));
  }

  &__table {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    padding: 0.75rem;
    font-size: 0.875rem;
  }
}
</style>
