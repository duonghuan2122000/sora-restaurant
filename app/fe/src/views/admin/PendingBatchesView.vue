<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { ApiError } from '@/lib/api'
import { confirmBatch, fetchPendingBatches, type PendingBatch } from '@/lib/serviceBatches'
import { Button } from '@/components/ui/button'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const batches = ref<PendingBatch[]>([])
const loading = ref(true)
const error = ref('')
const problem = ref('')
const busyId = ref<number | null>(null)

const generic = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'

async function load() {
  if (branchId.value === null) {
    loading.value = false
    return
  }
  loading.value = true
  error.value = ''
  try {
    batches.value = await fetchPendingBatches(branchId.value)
  } catch (e) {
    error.value = generic(e)
  } finally {
    loading.value = false
  }
}

async function confirm(b: PendingBatch) {
  if (branchId.value === null || busyId.value !== null) return
  busyId.value = b.id
  problem.value = ''
  try {
    await confirmBatch(branchId.value, b.id)
    batches.value = batches.value.filter((x) => x.id !== b.id)
  } catch (e) {
    problem.value = generic(e)
    // 409: lượt đã được xác nhận / phiên đã đóng → đồng bộ lại với server
    if (e instanceof ApiError && e.status === 409) await load()
  } finally {
    busyId.value = null
  }
}

watch(branchId, () => void load())
onMounted(load)
</script>

<template>
  <div class="sora-batches">
    <p v-if="branchId === null" data-testid="no-branch">Hãy chọn chi nhánh ở thanh trên.</p>
    <template v-else>
      <p v-if="problem" role="alert" data-testid="problem">{{ problem }}</p>
      <p v-if="loading" role="status">Đang tải…</p>
      <div v-else-if="error" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <p v-else-if="batches.length === 0" data-testid="empty">Không có lượt gọi nào chờ xác nhận.</p>
      <ul v-else class="sora-batches__list">
        <li v-for="b in batches" :key="b.id" class="sora-batches__item" data-testid="batch">
          <div class="sora-batches__head">
            <strong>{{ b.table_name }}</strong>
            <span class="sora-batches__meta">{{ b.source }}</span>
          </div>
          <p v-if="b.note" class="sora-batches__note">{{ b.note }}</p>
          <ul class="sora-batches__lines">
            <li v-for="it in b.items" :key="it.id">
              {{ it.qty }} × {{ it.name }}<em v-if="it.note"> — {{ it.note }}</em>
            </li>
          </ul>
          <Button :disabled="busyId === b.id" data-testid="confirm" @click="confirm(b)">Xác nhận</Button>
        </li>
      </ul>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-batches {
  &__list {
    display: grid;
    gap: 0.75rem;
    padding: 0;
    list-style: none;
  }

  &__item {
    display: grid;
    gap: 0.5rem;
    padding: 0.75rem;
    border: 1px solid currentColor;
    border-radius: 0.5rem;
  }

  &__meta {
    margin-left: 0.5rem;
  }

  &__lines {
    margin: 0;
    padding-left: 1rem;
  }
}
</style>
