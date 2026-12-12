<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { ApiError } from '@/lib/api'
import { formatVnd } from '@/lib/format'
import {
  canReopen,
  closeSession,
  fetchSessions,
  reopenSession,
  type TableSession,
} from '@/lib/tableSessions'
import { Button } from '@/components/ui/button'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)
const role = computed(() => auth.user?.role)

const sessions = ref<TableSession[]>([])
const loading = ref(true)
const error = ref('')
const problem = ref('')
const busyId = ref<number | null>(null)
const confirming = ref<number | null>(null)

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
    sessions.value = await fetchSessions(branchId.value)
  } catch (e) {
    error.value = generic(e)
  } finally {
    loading.value = false
  }
}

async function run(s: TableSession, act: typeof closeSession) {
  if (branchId.value === null || busyId.value !== null) return
  busyId.value = s.id
  problem.value = ''
  try {
    const r = await act(branchId.value, s.id)
    sessions.value = sessions.value.map((x) => (x.id === r.id ? r : x))
    confirming.value = null
  } catch (e) {
    // 409 còn món chưa phục vụ: giữ nguyên phiên, báo rõ lý do (server là nguồn quyết định)
    problem.value = generic(e)
  } finally {
    busyId.value = null
  }
}

watch(branchId, () => void load())
onMounted(load)
</script>

<template>
  <div class="sora-sessions">
    <p v-if="branchId === null" data-testid="no-branch">Hãy chọn chi nhánh ở thanh trên.</p>
    <template v-else>
      <p v-if="problem" role="alert" data-testid="problem">{{ problem }}</p>
      <p v-if="loading" role="status">Đang tải…</p>
      <div v-else-if="error" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <p v-else-if="sessions.length === 0" data-testid="empty">Chưa có bàn nào đang mở.</p>
      <ul v-else class="sora-sessions__list">
        <li
          v-for="s in sessions"
          :key="s.id"
          class="sora-sessions__item"
          :class="{ 'sora-sessions__item--closed': s.status === 'closed' }"
          data-testid="session-row"
        >
          <div>
            <strong>{{ s.table_name }}</strong>
            <span class="sora-sessions__meta">
              {{ s.status === 'open' ? 'Đang mở' : 'Đã đóng' }} · {{ formatVnd(s.items_total) }}
            </span>
          </div>
          <template v-if="s.status === 'open'">
            <Button
              v-if="confirming !== s.id"
              variant="outline"
              data-testid="close"
              @click="confirming = s.id"
            >
              Đóng bàn
            </Button>
            <div v-else class="sora-sessions__confirm">
              <span>Đóng bàn {{ s.table_name }}? Khách sẽ không gọi thêm được.</span>
              <Button :disabled="busyId === s.id" data-testid="confirm-close" @click="run(s, closeSession)">
                Xác nhận đóng
              </Button>
              <Button variant="outline" @click="confirming = null">Hủy</Button>
            </div>
          </template>
          <Button
            v-else-if="canReopen(s, role)"
            variant="outline"
            :disabled="busyId === s.id"
            data-testid="reopen"
            @click="run(s, reopenSession)"
          >
            Mở lại
          </Button>
        </li>
      </ul>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-sessions {
  display: flex;
  flex-direction: column;
  gap: 1rem;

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
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 0.75rem;
    padding: 0.75rem;
    border: 1px solid currentColor;
    border-radius: 0.5rem;

    &--closed {
      opacity: 0.7;
    }
  }

  &__meta {
    margin-left: 0.5rem;
  }

  &__confirm {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }
}
</style>
