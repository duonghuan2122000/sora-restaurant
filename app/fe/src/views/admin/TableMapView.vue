<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { ApiError } from '@/lib/api'
import { fetchTableMap, sittingText, STATE_LABEL, tableState, type MapArea, type MapTable } from '@/lib/tableMap'
import { emptyTables, mergeSession, mergeSources, moveSession, openSession } from '@/lib/tableMove'
import { Button } from '@/components/ui/button'
import { useServiceChannel } from '@/composables/useServiceChannel'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const router = useRouter()
const branchId = computed(() => auth.currentBranch?.id ?? null)
const areas = ref<MapArea[]>([])
const loading = ref(true)
const error = ref('')

let timer: ReturnType<typeof setInterval> | undefined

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
    areas.value = await fetchTableMap(branchId.value)
    if (silent) error.value = ''
  } catch (e) {
    if (!silent) error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    loading.value = false
  }
}

const moving = ref<MapTable | null>(null)
const targetId = ref<number | null>(null)
const moveError = ref('')
const targets = computed(() => emptyTables(areas.value))

function startMove(t: MapTable) {
  moving.value = t
  targetId.value = null
  moveError.value = ''
}

async function confirmMove() {
  const t = moving.value
  if (!t || t.session_id === null || targetId.value === null || branchId.value === null) return
  try {
    await moveSession(branchId.value, t.session_id, targetId.value)
    moving.value = null
    await load()
  } catch (e) {
    moveError.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  }
}

const openError = ref('')

function addItems(t: MapTable) {
  if (t.session_id === null) return
  void router.push({ name: 'admin-session-order', params: { id: t.session_id } })
}

async function openTable(t: MapTable) {
  if (branchId.value === null) return
  openError.value = ''
  try {
    await openSession(branchId.value, t.id)
  } catch (e) {
    openError.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  }
  await load()
}

const merging = ref<MapTable | null>(null)
const sourceId = ref<number | null>(null)
const mergeError = ref('')
const sources = computed(() => (merging.value ? mergeSources(areas.value, merging.value) : []))

function startMerge(t: MapTable) {
  merging.value = t
  sourceId.value = null
  mergeError.value = ''
}

async function confirmMerge() {
  const t = merging.value
  const src = sources.value.find((x) => x.id === sourceId.value)
  if (!t || t.session_id === null || !src || src.session_id === null || branchId.value === null) return
  try {
    await mergeSession(branchId.value, t.session_id, src.session_id)
    merging.value = null
    await load()
  } catch (e) {
    mergeError.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  }
}

// RT-11: khách gọi nhân viên thì bàn nhấp nháy ngay.
useServiceChannel(branchId, '.service.request.created', () => void load(true))
watch(branchId, () => void load())
onMounted(() => {
  void load()
  // Gọi nhân viên đến qua realtime (RT-11); thăm dò cho các thay đổi trạng thái bàn khác.
  timer = setInterval(() => void load(true), 10000)
})
onBeforeUnmount(() => clearInterval(timer))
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
        <Button variant="outline" @click="load()">Thử lại</Button>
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
            <Button v-if="t.status === 'empty'" size="sm" variant="outline" data-testid="open-btn" @click="openTable(t)">
              Mở bàn
            </Button>
            <template v-else>
              <span>{{ sittingText(t.seated_minutes) }}</span>
              <span>{{ `${t.items_count} món` }}</span>
              <Button size="sm" variant="outline" data-testid="move-btn" @click="startMove(t)">Chuyển bàn</Button>
              <Button size="sm" variant="outline" data-testid="merge-btn" @click="startMerge(t)">Gộp bàn</Button>
              <Button size="sm" variant="outline" data-testid="add-items" @click="addItems(t)">Thêm món</Button>
            </template>
          </li>
        </ul>
      </section>
      <p v-if="openError" role="alert" data-testid="open-error">{{ openError }}</p>
      <div v-if="moving" role="dialog" aria-label="Chuyển bàn" data-testid="move-panel" class="sora-map__move">
        <p>{{ `Chuyển ${moving.name} sang bàn trống:` }}</p>
        <p v-if="targets.length === 0">Không còn bàn trống.</p>
        <select v-else v-model="targetId" aria-label="Bàn đích" data-testid="move-target">
          <option :value="null" disabled>Chọn bàn</option>
          <option v-for="x in targets" :key="x.id" :value="x.id">{{ x.name }}</option>
        </select>
        <p v-if="moveError" role="alert">{{ moveError }}</p>
        <Button :disabled="targetId === null" data-testid="move-confirm" @click="confirmMove">Xác nhận</Button>
        <Button variant="outline" @click="moving = null">Hủy</Button>
      </div>
      <div v-if="merging" role="dialog" aria-label="Gộp bàn" data-testid="merge-panel" class="sora-map__move">
        <p>{{ `Gộp bàn khác vào ${merging.name} (bàn nguồn sẽ trống):` }}</p>
        <p v-if="sources.length === 0">Không có bàn nào khác đang có khách.</p>
        <select v-else v-model="sourceId" aria-label="Bàn nguồn" data-testid="merge-source">
          <option :value="null" disabled>Chọn bàn</option>
          <option v-for="x in sources" :key="x.id" :value="x.id">{{ x.name }}</option>
        </select>
        <p v-if="mergeError" role="alert">{{ mergeError }}</p>
        <Button :disabled="sourceId === null" data-testid="merge-confirm" @click="confirmMerge">Xác nhận</Button>
        <Button variant="outline" @click="merging = null">Hủy</Button>
      </div>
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

  &__table--call {
    animation: sora-map-blink 1s steps(2, start) infinite;
  }

  &__move {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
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

@keyframes sora-map-blink {
  to {
    opacity: 0.35;
  }
}

@media (prefers-reduced-motion: reduce) {
  .sora-map__table--call {
    animation: none;
  }
}
</style>
