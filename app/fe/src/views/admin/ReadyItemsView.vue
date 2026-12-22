<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { ApiError } from '@/lib/api'
import { fetchReadyItems, serveItem, type ReadyItem } from '@/lib/readyItems'
import { Button } from '@/components/ui/button'
import ConnectionBanner from '@/components/ConnectionBanner.vue'
import { useServiceChannel } from '@/composables/useServiceChannel'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const items = ref<ReadyItem[]>([])
const loading = ref(true)
const error = ref('')
const problem = ref('')
const busyId = ref<number | null>(null)

const generic = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'

async function load(silent = false) {
  if (branchId.value === null) {
    loading.value = false
    return
  }
  if (!silent) {
    loading.value = true
    error.value = ''
  }
  try {
    items.value = await fetchReadyItems(branchId.value)
    if (silent) error.value = ''
  } catch (e) {
    if (!silent) error.value = generic(e)
  } finally {
    loading.value = false
  }
}

async function serve(it: ReadyItem) {
  if (branchId.value === null || busyId.value !== null) return
  busyId.value = it.id
  problem.value = ''
  try {
    await serveItem(branchId.value, it.id)
    items.value = items.value.filter((x) => x.id !== it.id)
  } catch (e) {
    problem.value = generic(e)
    // 409: món đã được bưng / bị hủy → đồng bộ lại với server
    if (e instanceof ApiError && e.status === 409) await load()
  } finally {
    busyId.value = null
  }
}

useServiceChannel(branchId, '.order.ready.changed', () => void load(true))
watch(branchId, () => void load())
onMounted(() => void load())
</script>

<template>
  <div class="sora-ready">
    <ConnectionBanner />
    <p v-if="branchId === null" data-testid="no-branch">Hãy chọn chi nhánh ở thanh trên.</p>
    <template v-else>
      <p v-if="problem" role="alert" data-testid="problem">{{ problem }}</p>
      <p v-if="loading" role="status">Đang tải…</p>
      <div v-else-if="error" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load()">Thử lại</Button>
      </div>
      <p v-else-if="items.length === 0" data-testid="empty">Không có món nào chờ bưng.</p>
      <ul v-else class="sora-ready__list">
        <li v-for="it in items" :key="it.id" class="sora-ready__item" data-testid="ready-item">
          <div class="sora-ready__head">
            <strong>{{ it.table_name }}</strong>
            <span>{{ it.qty }} × {{ it.name }}</span>
            <em v-if="it.note"> — {{ it.note }}</em>
          </div>
          <Button :disabled="busyId === it.id" data-testid="serve" @click="serve(it)">Đã bưng</Button>
        </li>
      </ul>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-ready {
  &__list {
    display: grid;
    gap: 0.75rem;
    padding: 0;
    list-style: none;
  }

  &__item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    padding: 0.75rem;
    border: 1px solid currentColor;
    border-radius: 0.5rem;
  }

  &__head {
    display: grid;
    gap: 0.25rem;
  }
}
</style>
