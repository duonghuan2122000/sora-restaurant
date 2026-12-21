<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { ApiError } from '@/lib/api'
import {
  fetchKitchenAlertMinutes,
  fetchKitchenItems,
  groupByBatch,
  isOverdue,
  KITCHEN_ALERT_DEFAULT,
  markBatchReady,
  markItemReady,
  mergeItems,
  optionLabels,
  STATION_LABELS,
  subscribeKitchen,
  undoReady,
  waitMinutes,
  type KdsCard,
  type KitchenItem,
  type Station,
} from '@/lib/kdsCards'
import { Button } from '@/components/ui/button'
import CancelItemDialog from '@/components/admin/CancelItemDialog.vue'
import ConnectionBanner from '@/components/ConnectionBanner.vue'
import { cancelItem } from '@/lib/serviceBatches'
import { useAuthStore } from '@/stores/auth'
import { useEcho } from '@/composables/useEcho'
import AlertSoundToggle from '@/components/AlertSoundToggle.vue'
import { useAlertSound } from '@/composables/useAlertSound'
import { useResyncOnReconnect } from '@/composables/useResyncOnReconnect'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)
// Bếp lấy trạm từ tài khoản (BE bỏ qua ?station); owner/manager bắt buộc chọn trạm.
const isKitchen = computed(() => auth.user?.role === 'kitchen')
// Hủy món đang làm (BR-09): chỉ Manager/Owner.
const canCancel = computed(() => auth.user?.role === 'owner' || auth.user?.role === 'manager')
const station = ref<Station>('kitchen')

const cards = ref<KdsCard[]>([])
const { beepIfNew } = useAlertSound()
let loaded = false
const merged = ref(false)
const mergedItems = computed(() => mergeItems(cards.value.flatMap((c) => c.items)))
const alertMinutes = ref(KITCHEN_ALERT_DEFAULT)
const loading = ref(true)
const error = ref('')
const now = ref(Date.now())
let timer: ReturnType<typeof setInterval> | undefined

async function load(silent = false) {
  if (branchId.value === null) {
    loading.value = false
    return
  }
  if (!silent) loading.value = true
  error.value = ''
  try {
    // K-05: đọc ngưỡng cảnh báo không chặn hiển thị thẻ; lỗi thì giữ mặc định 15.
    void fetchKitchenAlertMinutes(branchId.value)
      .then((s) => {
        if (Number.isFinite(s?.kitchen_alert_minutes)) alertMinutes.value = s.kitchen_alert_minutes
      })
      .catch(() => {
        alertMinutes.value = KITCHEN_ALERT_DEFAULT
      })
    const prevIds = silent && loaded ? cards.value.map((c) => c.batch_id) : null
    cards.value = groupByBatch(
      await fetchKitchenItems(branchId.value, isKitchen.value ? undefined : station.value),
    )
    beepIfNew(prevIds, cards.value.map((c) => c.batch_id))
    loaded = true
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    loading.value = false
  }
}

// RT-05: nghe kênh bếp của chi nhánh đang chọn; có sự kiện xác nhận/hủy món thì tải lại danh sách.
const { echo } = useEcho()
let unsubscribeKitchen: (() => void) | undefined
useResyncOnReconnect(() => void load(true))

function watchKitchen(id: number | null) {
  unsubscribeKitchen?.()
  unsubscribeKitchen = undefined
  if (id !== null) unsubscribeKitchen = subscribeKitchen(echo, id, () => void load(true))
}

const time = (iso: string) =>
  new Date(iso).toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit' })

// K-04: chuyển trạng thái Đang làm → Sẵn sàng + Hoàn tác trong 10 giây.
const UNDO_MS = 10_000
const moving = ref(false)
const undo = ref<{ ids: number[]; label: string; deadline: number } | null>(null)
const remaining = ref(0)
let undoTimer: ReturnType<typeof setInterval> | undefined

function clearUndo() {
  if (undoTimer) clearInterval(undoTimer)
  undoTimer = undefined
  undo.value = null
  remaining.value = 0
}

function showUndo(ids: number[], label: string) {
  clearUndo()
  if (ids.length === 0) return
  undo.value = { ids, label, deadline: Date.now() + UNDO_MS }
  remaining.value = UNDO_MS / 1000
  undoTimer = setInterval(() => {
    const left = undo.value ? Math.ceil((undo.value.deadline - Date.now()) / 1000) : 0
    if (left <= 0) clearUndo()
    else remaining.value = left
  }, 1000)
}

async function handleMoveError(e: unknown) {
  const msg = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  problem.value = msg
  // 409/404: món/lượt đã đổi trạng thái hoặc phiên đóng → đồng bộ lại với server.
  if (e instanceof ApiError && (e.status === 409 || e.status === 404)) {
    clearUndo()
    await load()
  }
}

async function moveReady(kind: 'item' | 'batch', batchId: number, itemId?: number) {
  if (branchId.value === null || moving.value) return
  moving.value = true
  problem.value = ''
  try {
    // Bếp không gửi ?station; owner/manager gửi trạm đang chọn.
    const st = isKitchen.value ? undefined : station.value
    const result =
      kind === 'item'
        ? await markItemReady(branchId.value, itemId as number, st)
        : await markBatchReady(branchId.value, batchId, st)
    const done = new Set(result.ids)
    cards.value = cards.value
      .map((c) => ({ ...c, items: c.items.filter((it) => !done.has(it.id)) }))
      .filter((c) => c.items.length > 0)
    showUndo(result.ids, kind === 'item' ? 'món' : 'cả thẻ')
  } catch (e) {
    await handleMoveError(e)
  } finally {
    moving.value = false
  }
}

async function confirmUndo() {
  const current = undo.value
  if (!current || branchId.value === null || moving.value) return
  moving.value = true
  problem.value = ''
  try {
    await undoReady(branchId.value, current.ids, isKitchen.value ? undefined : station.value)
    clearUndo()
    await load()
  } catch (e) {
    clearUndo()
    await handleMoveError(e)
  } finally {
    moving.value = false
  }
}

// Hủy món đang làm (S-06): chỉ Manager/Owner, bắt buộc lý do.
const problem = ref('')
const cancelTarget = ref<{ batchId: number; item: KitchenItem } | null>(null)
const cancelBusy = ref(false)
const cancelError = ref('')

function openCancel(batchId: number, item: KitchenItem) {
  cancelTarget.value = { batchId, item }
  cancelError.value = ''
}

function closeCancel() {
  if (cancelBusy.value) return
  cancelTarget.value = null
  cancelError.value = ''
}

async function confirmCancel(reason: string | null) {
  const target = cancelTarget.value
  if (!target || branchId.value === null || cancelBusy.value) return
  cancelBusy.value = true
  cancelError.value = ''
  problem.value = ''
  try {
    await cancelItem(branchId.value, target.item.id, reason)
    cards.value = cards.value
      .map((c) => (c.batch_id === target.batchId ? { ...c, items: c.items.filter((it) => it.id !== target.item.id) } : c))
      .filter((c) => c.items.length > 0)
    cancelTarget.value = null
  } catch (e) {
    const msg = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
    // 409/404: món đã đổi trạng thái hoặc không còn → đồng bộ lại với server
    if (e instanceof ApiError && (e.status === 409 || e.status === 404)) {
      problem.value = msg
      cancelTarget.value = null
      await load()
    } else {
      cancelError.value = msg
    }
  } finally {
    cancelBusy.value = false
  }
}

watch(branchId, (id) => {
  alertMinutes.value = KITCHEN_ALERT_DEFAULT
  watchKitchen(id)
})
watch([branchId, station], () => {
  clearUndo()
  void load()
})
onMounted(() => {
  watchKitchen(branchId.value)
  void load()
  // Lưới an toàn: cập nhật thời gian chờ và thăm dò lại mỗi 30 giây; sự kiện realtime (RT-05) vẫn tải ngay.
  timer = setInterval(() => {
    now.value = Date.now()
    void load(true)
  }, 30000)
})
onBeforeUnmount(() => {
  unsubscribeKitchen?.()
  unsubscribeKitchen = undefined
  clearInterval(timer)
  clearUndo()
})
</script>

<template>
  <div class="sora-kds-board">
    <ConnectionBanner />
    <AlertSoundToggle />
    <p v-if="branchId === null" data-testid="no-branch">Hãy chọn chi nhánh ở thanh trên.</p>
    <template v-else>
      <label v-if="!isKitchen" class="sora-kds-board__station">
        Trạm
        <select v-model="station" data-testid="station-select">
          <option v-for="(label, key) in STATION_LABELS" :key="key" :value="key">{{ label }}</option>
        </select>
      </label>
      <label class="sora-kds-board__station">
        <input v-model="merged" type="checkbox" data-testid="merge-toggle" /> Gộp món
      </label>
      <p v-if="problem" role="alert" data-testid="problem">{{ problem }}</p>
      <div v-if="undo" class="sora-kds-board__undo" role="status" data-testid="undo-bar">
        Đã chuyển {{ undo.label }} sang Sẵn sàng.
        <Button size="sm" :disabled="moving" data-testid="undo-button" @click="confirmUndo">
          Hoàn tác ({{ remaining }}s)
        </Button>
      </div>
      <p v-if="loading" role="status">Đang tải…</p>
      <div v-else-if="error" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load()">Thử lại</Button>
      </div>
      <p v-else-if="cards.length === 0" data-testid="empty">Không có món nào cần làm.</p>
      <ul v-else-if="merged" class="sora-kds-card__items" data-testid="merged-list">
        <li v-for="(m, i) in mergedItems" :key="i" data-testid="merged-item">
          <span class="sora-kds-card__qty">{{ m.name }} × {{ m.qty }}</span>
          <span v-if="m.options.length" class="sora-kds-card__opts"> ({{ m.options.join(', ') }})</span>
          <span class="sora-kds-card__opts"> — {{ m.tables.join(', ') }}</span>
          <p v-if="m.note" class="sora-kds-card__note">{{ m.note }}</p>
        </li>
      </ul>
      <ul v-else class="sora-kds-board__grid">
        <li
          v-for="c in cards"
          :key="c.batch_id"
          :class="['sora-kds-card', { 'sora-kds-card--alert': isOverdue(c.since, now, alertMinutes) }]"
          data-testid="kds-card"
        >
          <div class="sora-kds-card__head">
            <strong class="sora-kds-card__table">{{ c.table_name }}</strong>
            <span data-testid="card-time">{{ time(c.since) }}</span>
            <span class="sora-kds-card__wait" data-testid="card-wait"
              >{{ waitMinutes(c.since, now) }} phút</span
            >
            <Button
              size="sm"
              :disabled="moving"
              data-testid="kds-card-ready"
              @click="moveReady('batch', c.batch_id)"
            >
              Sẵn sàng cả thẻ
            </Button>
          </div>
          <p v-if="c.batch_note" class="sora-kds-card__note" data-testid="batch-note">
            {{ c.batch_note }}
          </p>
          <ul class="sora-kds-card__items">
            <li v-for="it in c.items" :key="it.id" data-testid="kds-item">
              <span class="sora-kds-card__qty">{{ it.qty }} ×</span> {{ it.name }}
              <span v-if="optionLabels(it.options).length" class="sora-kds-card__opts">
                ({{ optionLabels(it.options).join(', ') }})
              </span>
              <p v-if="it.note" class="sora-kds-card__note" data-testid="item-note">{{ it.note }}</p>
              <Button
                size="sm"
                :disabled="moving"
                data-testid="kds-item-ready"
                @click="moveReady('item', c.batch_id, it.id)"
              >
                Sẵn sàng
              </Button>
              <Button
                v-if="canCancel"
                size="sm"
                variant="outline"
                :disabled="cancelBusy"
                data-testid="kds-cancel"
                @click="openCancel(c.batch_id, it)"
              >
                Hủy món
              </Button>
            </li>
          </ul>
        </li>
      </ul>
    </template>
    <CancelItemDialog
      v-if="cancelTarget"
      :label="`${cancelTarget.item.qty} × ${cancelTarget.item.name}`"
      :required="true"
      :busy="cancelBusy"
      :error="cancelError"
      @confirm="confirmCancel"
      @close="closeCancel"
    />
  </div>
</template>

<style scoped lang="scss">
.sora-kds-board {
  &__station {
    display: inline-flex;
    gap: 0.5rem;
    align-items: center;
    margin-bottom: 1rem;

    select {
      background: var(--card);
      border: 1px solid var(--border);
      border-radius: 0.375rem;
      padding: 0.25rem 0.5rem;
    }
  }

  &__undo {
    display: inline-flex;
    gap: 0.75rem;
    align-items: center;
    margin-bottom: 1rem;
    padding: 0.5rem 0.75rem;
    border: 1px solid var(--border);
    border-radius: 0.5rem;
    background: var(--card);
  }

  &__grid {
    display: grid;
    gap: 1rem;
    padding: 0;
    list-style: none;
    grid-template-columns: repeat(auto-fill, minmax(18rem, 1fr));
  }
}

.sora-kds-card {
  padding: 1rem;
  border: 1px solid var(--border);
  border-radius: 0.5rem;
  background: var(--card);

  &__head {
    display: flex;
    align-items: baseline;
    gap: 0.75rem;
    margin-bottom: 0.5rem;
  }

  &__table {
    font-size: 1.75rem;
  }

  &__wait {
    margin-left: auto;
    font-weight: 700;
  }

  &__items {
    display: grid;
    gap: 0.5rem;
    padding: 0;
    list-style: none;
  }

  &__qty {
    font-weight: 700;
  }

  &__opts {
    opacity: 0.8;
  }

  // Ghi chú tô nổi để bếp không bỏ sót.
  &__note {
    margin: 0.25rem 0;
    padding: 0.25rem 0.5rem;
    border-radius: 0.25rem;
    background: #facc15;
    color: #1c1917;
    font-weight: 700;
  }

  // K-05: thẻ quá ngưỡng cảnh báo bếp — viền/nền đỏ, giờ chờ nổi bật trên nền tối KDS.
  &--alert {
    border: 2px solid #ef4444;
    background: rgba(239, 68, 68, 0.18);

    .sora-kds-card__wait {
      color: #fca5a5;
    }
  }
}
</style>
