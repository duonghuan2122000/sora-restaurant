<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { ApiError } from '@/lib/api'
import {
  acknowledgeServiceRequest,
  fetchServiceRequests,
  isRequestOverdue,
  REQUEST_STATUS_LABEL,
  requestTypeLabel,
  resolveServiceRequest,
  staffRequestError,
  type StaffServiceRequest,
} from '@/lib/serviceRequests'
import { Button } from '@/components/ui/button'
import ConnectionBanner from '@/components/ConnectionBanner.vue'
import AlertSoundToggle from '@/components/AlertSoundToggle.vue'
import { useAlertSound } from '@/composables/useAlertSound'
import { useServiceChannel } from '@/composables/useServiceChannel'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const items = ref<StaffServiceRequest[]>([])
const loading = ref(true)
const error = ref('')
const problem = ref('')
const busyId = ref<number | null>(null)
let timer: ReturnType<typeof setInterval> | undefined
let clock: ReturnType<typeof setInterval> | undefined
const { beep, beepIfNew } = useAlertSound()
const now = ref(Date.now())
let loaded = false

// RT-10: id đang tô đỏ (chờ quá 3 phút).
const overdueIds = computed(() => items.value.filter((i) => isRequestOverdue(i, now.value)).map((i) => i.id))

// Tập id đã "ghi nhận" là quá hạn ở lần kiểm tra trước — null nghĩa là chưa kiểm tra lần nào,
// dùng để không kêu ở lần kiểm tra đầu tiên dù khi đó đã có sẵn yêu cầu quá hạn.
let seenOverdue: number[] | null = null

function checkOverdueBeep() {
  const current = overdueIds.value
  if (seenOverdue !== null && current.some((id) => !seenOverdue!.includes(id))) beep()
  seenOverdue = current
}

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
    const prevIds = silent && loaded ? items.value.map((i) => i.id) : null
    items.value = await fetchServiceRequests(branchId.value)
    beepIfNew(prevIds, items.value.map((i) => i.id))
    loaded = true
    if (silent) error.value = ''
  } catch (e) {
    if (!silent) error.value = staffRequestError(e)
  } finally {
    loading.value = false
    checkOverdueBeep()
  }
}

async function run(item: StaffServiceRequest, action: 'acknowledge' | 'resolve') {
  if (branchId.value === null || busyId.value !== null) return
  busyId.value = item.id
  problem.value = ''
  try {
    if (action === 'acknowledge') await acknowledgeServiceRequest(branchId.value, item.id)
    else await resolveServiceRequest(branchId.value, item.id)
    await load(true)
  } catch (e) {
    problem.value = staffRequestError(e)
    if (e instanceof ApiError && e.status === 409) await load(true)
  } finally {
    busyId.value = null
  }
}

const time = (iso: string) =>
  new Date(iso.replace(' ', 'T')).toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit' })

useServiceChannel(branchId, '.service.request.created', () => void load(true))
watch(branchId, () => void load())
onMounted(() => {
  void load()
  // Yêu cầu mới đến qua realtime (RT-11); thăm dò để thấy thiết bị khác tiếp nhận / xử lý xong.
  timer = setInterval(() => void load(true), 10000)
  // RT-10: tick mỗi giây để cập nhật class tô đỏ và nhắc âm thanh khi có yêu cầu vừa vượt ngưỡng, không gọi API.
  clock = setInterval(() => {
    now.value = Date.now()
    checkOverdueBeep()
  }, 1000)
})
onBeforeUnmount(() => {
  clearInterval(timer)
  clearInterval(clock)
})
</script>

<template>
  <div class="sora-requests">
    <ConnectionBanner />
    <AlertSoundToggle />
    <p v-if="branchId === null" data-testid="no-branch">Hãy chọn chi nhánh ở thanh trên.</p>
    <template v-else>
      <p v-if="problem" role="alert" data-testid="problem">{{ problem }}</p>
      <p v-if="loading" role="status">Đang tải…</p>
      <div v-else-if="error" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load()">Thử lại</Button>
      </div>
      <p v-else-if="items.length === 0" data-testid="empty">Chưa có yêu cầu nào cần xử lý.</p>
      <ul v-else class="sora-requests__list">
        <li
          v-for="it in items"
          :key="it.id"
          class="sora-requests__item"
          :class="{ 'sora-requests__item--overdue': isRequestOverdue(it, now) }"
          :data-overdue="isRequestOverdue(it, now)"
          data-testid="request-item"
        >
          <div class="sora-requests__head">
            <strong>{{ it.table_name }}</strong>
            <span class="sora-requests__type">{{ requestTypeLabel(it.type) }}</span>
            <span class="sora-requests__status" :data-status="it.status">
              {{ REQUEST_STATUS_LABEL[it.status] }}
            </span>
            <span class="sora-requests__time">{{ time(it.created_at) }}</span>
          </div>
          <p v-if="it.note" class="sora-requests__note" data-testid="request-note">{{ it.note }}</p>
          <p v-if="it.handled_by_name" class="sora-requests__handler">Đang xử lý: {{ it.handled_by_name }}</p>
          <div class="sora-requests__actions">
            <Button
              v-if="it.status === 'pending'"
              size="sm"
              variant="outline"
              :disabled="busyId === it.id"
              data-testid="acknowledge"
              @click="run(it, 'acknowledge')"
            >
              Tiếp nhận
            </Button>
            <Button
              size="sm"
              :disabled="busyId === it.id"
              data-testid="resolve"
              @click="run(it, 'resolve')"
            >
              Xử lý xong
            </Button>
          </div>
        </li>
      </ul>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-requests {
  &__list {
    display: grid;
    gap: 0.75rem;
    padding: 0;
    list-style: none;
  }

  &__item {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
    padding: 0.75rem;
    border: 1px solid var(--border);
    border-radius: 0.5rem;
    background: var(--card);

    &--overdue {
      border-color: #dc2626;
      background: #fee2e2;
    }
  }

  &__head {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.5rem;
  }

  &__type {
    font-weight: 600;
  }

  &__status {
    padding: 0.125rem 0.5rem;
    border-radius: 999px;
    font-size: 0.8125rem;
    background: #fde68a;
    color: #78350f;

    &[data-status='acknowledged'] {
      background: #bfdbfe;
      color: #1e3a8a;
    }
  }

  &__time {
    margin-left: auto;
    font-size: 0.8125rem;
    opacity: 0.75;
  }

  &__note {
    margin: 0;
  }

  &__handler {
    margin: 0;
    font-size: 0.875rem;
    opacity: 0.8;
  }

  &__actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
}
</style>
