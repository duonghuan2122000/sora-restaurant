<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Button } from '@/components/ui/button'
import { ApiError } from '@/lib/api'
import { formatVnd } from '@/lib/format'
import { approveOwnItem, fetchOwnItems, rejectOwnItem, type OwnItem } from '@/lib/ownItems'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const items = ref<OwnItem[]>([])
const loading = ref(false)
const error = ref('')
const actionError = ref('')
const rejectingId = ref<number | null>(null)
const reason = ref('')
const busy = ref(false)
// Chỉ nhận kết quả của lần gọi mới nhất.
let seq = 0

async function load() {
  const mine = ++seq
  items.value = []
  error.value = ''
  loading.value = false
  if (branchId.value === null) return
  loading.value = true
  try {
    const all = await fetchOwnItems(branchId.value)
    if (mine === seq) items.value = all.filter((i) => i.approval_status === 'pending')
  } catch (e) {
    if (mine === seq)
      error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    if (mine === seq) loading.value = false
  }
}

async function act(id: number, call: (b: number) => Promise<OwnItem>) {
  if (branchId.value === null || busy.value) return
  busy.value = true
  actionError.value = ''
  try {
    await call(branchId.value)
    items.value = items.value.filter((i) => i.id !== id)
    rejectingId.value = null
  } catch (e) {
    // 409 item_not_pending: món đã được xử lý ở nơi khác → tải lại danh sách.
    actionError.value =
      e instanceof ApiError
        ? (e.errors.reason?.[0] ?? e.message)
        : 'Đã có lỗi xảy ra, vui lòng thử lại.'
    if (e instanceof ApiError && e.status === 409) await load()
  } finally {
    busy.value = false
  }
}

function startReject(id: number) {
  rejectingId.value = id
  reason.value = ''
  actionError.value = ''
}

watch(branchId, load)
load()
</script>

<template>
  <div class="sora-pending">
    <p v-if="branchId === null" class="sora-pending__state" data-testid="no-branch">
      Chọn chi nhánh ở thanh trên để xem món chờ duyệt.
    </p>
    <p v-else-if="loading" class="sora-pending__state" role="status">Đang tải…</p>
    <div v-else-if="error" class="sora-pending__state" role="alert">
      <p>{{ error }}</p>
      <Button variant="outline" @click="load">Thử lại</Button>
    </div>
    <p v-else-if="!items.length" class="sora-pending__state" data-testid="empty">
      Không có món nào đang chờ duyệt.
    </p>
    <template v-else>
      <p v-if="actionError" role="alert" data-testid="action-error">{{ actionError }}</p>
      <ul class="sora-pending__list">
        <li v-for="it in items" :key="it.id" data-testid="pending-row">
          <div>
            <strong>{{ it.name }}</strong> — {{ formatVnd(it.price) }}
            <p v-if="it.description">{{ it.description }}</p>
          </div>
          <form
            v-if="rejectingId === it.id"
            @submit.prevent="act(it.id, (b) => rejectOwnItem(b, it.id, reason.trim()))"
          >
            <input
              v-model="reason"
              maxlength="500"
              placeholder="Lý do từ chối"
              data-testid="reason"
            />
            <Button
              type="submit"
              variant="destructive"
              :disabled="busy || !reason.trim()"
              data-testid="confirm-reject"
            >
              Xác nhận từ chối
            </Button>
            <Button type="button" variant="outline" @click="rejectingId = null">Hủy</Button>
          </form>
          <div v-else>
            <Button
              :disabled="busy"
              data-testid="approve"
              @click="act(it.id, (b) => approveOwnItem(b, it.id))"
            >
              Duyệt
            </Button>
            <Button
              variant="outline"
              :disabled="busy"
              data-testid="reject"
              @click="startReject(it.id)"
            >
              Từ chối
            </Button>
          </div>
        </li>
      </ul>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-pending {
  &__state {
    padding: 2rem 0;
    text-align: center;
    color: var(--muted-foreground);
  }

  &__list {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    list-style: none;
    padding: 0;

    li {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      justify-content: space-between;
      gap: 0.75rem;
      padding: 0.75rem;
      border: 1px solid var(--border);
      border-radius: 0.5rem;
    }

    input {
      padding: 0.25rem 0.5rem;
      border: 1px solid var(--border);
      border-radius: 0.375rem;
      background: transparent;
    }
  }
}
</style>
