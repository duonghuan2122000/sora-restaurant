<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { ApiError } from '@/lib/api'
import {
  cancelItem,
  confirmBatch,
  fetchPendingBatches,
  updateBatch,
  type BatchPatch,
  type PendingBatch,
  type PendingItem,
} from '@/lib/serviceBatches'
import { Button } from '@/components/ui/button'
import CancelItemDialog from '@/components/admin/CancelItemDialog.vue'
import ConnectionBanner from '@/components/ConnectionBanner.vue'
import { useEcho } from '@/composables/useEcho'
import AlertSoundToggle from '@/components/AlertSoundToggle.vue'
import { useAlertSound } from '@/composables/useAlertSound'
import { useResyncOnReconnect } from '@/composables/useResyncOnReconnect'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)
const { echo } = useEcho()

const batches = ref<PendingBatch[]>([])
const { beepIfNew } = useAlertSound()
let loaded = false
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
  if (!silent) loading.value = true
  error.value = ''
  try {
    const prevIds = silent && loaded ? batches.value.map((b) => b.id) : null
    batches.value = (await fetchPendingBatches(branchId.value)).filter((b) => b.items.length > 0)
    beepIfNew(prevIds, batches.value.map((b) => b.id))
    loaded = true
  } catch (e) {
    error.value = generic(e)
  } finally {
    if (!silent) loading.value = false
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

// Sửa lượt (S-04): bản nháp theo id lượt; qty chỉ giảm, 0 = bỏ món.
interface Draft { note: string; items: { id: number; qty: number; note: string }[] }
const drafts = ref<Record<number, Draft>>({})
const editError = ref<Record<number, string>>({})
const NOTE_MAX = 500

function startEdit(b: PendingBatch) {
  drafts.value[b.id] = {
    note: b.note ?? '',
    items: b.items.map((i) => ({ id: i.id, qty: i.qty, note: i.note ?? '' })),
  }
  delete editError.value[b.id]
}

function stopEdit(id: number) {
  delete drafts.value[id]
  delete editError.value[id]
}

async function save(b: PendingBatch) {
  const d = drafts.value[b.id]
  if (!d || branchId.value === null || busyId.value !== null) return
  const items: NonNullable<BatchPatch['items']> = []
  for (const it of b.items) {
    const di = d.items.find((x) => x.id === it.id)!
    const qty = Math.trunc(Number(di.qty))
    if (!(qty >= 0 && qty <= it.qty)) {
      editError.value[b.id] = `Số lượng "${it.name}" phải từ 0 đến ${it.qty}.`
      return
    }
    const patch: { id: number; qty?: number; note?: string | null } = { id: it.id }
    if (qty !== it.qty) patch.qty = qty
    if (di.note.trim() !== (it.note ?? '')) patch.note = di.note.trim() || null
    if (patch.qty !== undefined || patch.note !== undefined) items.push(patch)
  }
  const kept = b.items.filter((it) => (items.find((p) => p.id === it.id)?.qty ?? it.qty) > 0)
  if (kept.length === 0) {
    editError.value[b.id] = 'Không thể bỏ hết món — hãy hủy món/lượt gọi.'
    return
  }
  if (d.note.length > NOTE_MAX) {
    editError.value[b.id] = `Ghi chú lượt tối đa ${NOTE_MAX} ký tự.`
    return
  }
  const body: BatchPatch = {}
  if (d.note.trim() !== (b.note ?? '')) body.note = d.note.trim() || null
  if (items.length) body.items = items
  if (Object.keys(body).length === 0) return stopEdit(b.id)
  busyId.value = b.id
  editError.value[b.id] = ''
  try {
    const res = await updateBatch(branchId.value, b.id, body)
    b.note = res.note
    b.items = b.items
      .map((it) => {
        const r = res.items.find((x) => x.id === it.id)
        return r ? { ...it, qty: r.qty, note: r.note } : it
      })
      .filter((it) => it.qty > 0)
    stopEdit(b.id)
  } catch (e) {
    const msg = e instanceof ApiError && e.status === 422
      ? Object.values(e.errors).flat().join(' ') || e.message
      : generic(e)
    editError.value[b.id] = msg
    // 409: lượt đã xác nhận / phiên đã đóng → đồng bộ lại
    if (e instanceof ApiError && e.status === 409) {
      problem.value = msg
      await load()
    }
  } finally {
    busyId.value = null
  }
}

// Hủy món (S-06): món Chờ xác nhận, lý do tùy chọn.
const cancelTarget = ref<{ batchId: number; item: PendingItem } | null>(null)
const cancelBusy = ref(false)
const cancelError = ref('')

function openCancel(b: PendingBatch, it: PendingItem) {
  cancelTarget.value = { batchId: b.id, item: it }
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
  try {
    await cancelItem(branchId.value, target.item.id, reason)
    batches.value = batches.value
      .map((b) => (b.id === target.batchId ? { ...b, items: b.items.filter((it) => it.id !== target.item.id) } : b))
      .filter((b) => b.items.length > 0)
    cancelTarget.value = null
  } catch (e) {
    const msg = generic(e)
    // 409/404: món đã được xử lý/xác nhận hoặc phiên đã đóng → đồng bộ lại với server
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

// RT-04: nghe lượt gọi mới của chi nhánh đang làm việc → tải lại danh sách chờ xác nhận.
let channel: ReturnType<typeof echo.private> | null = null

function unsubscribeBranch() {
  if (!channel) return
  echo.leaveChannel(channel.name)
  channel = null
}

function subscribeBranch(id: number | null) {
  unsubscribeBranch()
  if (id === null) return
  channel = echo.private(`branch.${id}.service`)
  // Dấu "." đầu bắt buộc vì backend phát tên sự kiện có dấu chấm (`order.batch.created`), không có namespace.
  channel.listen('.order.batch.created', () => void load(true))
}

// BR-12 (RT-12): nối lại sau khi mất kết nối thì tải lại danh sách.
useResyncOnReconnect(() => void load(true))
onBeforeUnmount(unsubscribeBranch)
watch(
  branchId,
  (id) => {
    subscribeBranch(id)
    void load()
  },
  { immediate: true },
)
</script>

<template>
  <div class="sora-batches">
    <ConnectionBanner />
    <AlertSoundToggle />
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
          <template v-if="drafts[b.id]">
            <label>Ghi chú lượt
              <textarea v-model="drafts[b.id]!.note" :maxlength="NOTE_MAX" data-testid="edit-batch-note" />
            </label>
            <ul class="sora-batches__lines">
              <li v-for="(di, i) in drafts[b.id]!.items" :key="di.id">
                <label>{{ b.items[i]!.name }}
                  <input v-model.number="di.qty" type="number" min="0" :max="b.items[i]!.qty" data-testid="edit-qty" />
                </label>
                <input v-model="di.note" type="text" aria-label="Ghi chú món" data-testid="edit-item-note" />
              </li>
            </ul>
            <p v-if="editError[b.id]" role="alert" data-testid="edit-error">{{ editError[b.id] }}</p>
            <div>
              <Button :disabled="busyId === b.id" data-testid="save" @click="save(b)">Lưu</Button>
              <Button variant="outline" :disabled="busyId === b.id" data-testid="cancel" @click="stopEdit(b.id)">Hủy sửa</Button>
            </div>
          </template>
          <template v-else>
            <p v-if="b.note" class="sora-batches__note">{{ b.note }}</p>
            <ul class="sora-batches__lines">
              <li v-for="it in b.items" :key="it.id">
                <span>{{ it.qty }} × {{ it.name }}<em v-if="it.note"> — {{ it.note }}</em></span>
                <Button
                  size="sm"
                  variant="outline"
                  :disabled="busyId === b.id || cancelBusy"
                  data-testid="cancel-item"
                  @click="openCancel(b, it)"
                >
                  Hủy món
                </Button>
              </li>
            </ul>
            <div>
              <Button variant="outline" :disabled="busyId === b.id" data-testid="edit" @click="startEdit(b)">Sửa</Button>
              <Button :disabled="busyId === b.id" data-testid="confirm" @click="confirm(b)">Xác nhận</Button>
            </div>
          </template>
        </li>
      </ul>
    </template>
    <CancelItemDialog
      v-if="cancelTarget"
      :label="`${cancelTarget.item.qty} × ${cancelTarget.item.name}`"
      :required="false"
      :busy="cancelBusy"
      :error="cancelError"
      @confirm="confirmCancel"
      @close="closeCancel"
    />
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

    li {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      justify-content: space-between;
      gap: 0.25rem 0.5rem;
    }
  }
}
</style>
