<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Button } from '@/components/ui/button'
import AreaFormDialog from '@/components/admin/AreaFormDialog.vue'
import { ApiError } from '@/lib/api'
import { deleteArea, fetchAreas, reorderAreas, type Area } from '@/lib/areas'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const rows = ref<Area[]>([])
const loading = ref(true)
const error = ref('')
const notice = ref('')
const problem = ref('')
/** `null` = đóng; `{ area: null }` = thêm mới. */
const dialog = ref<{ area: Area | null } | null>(null)
const confirming = ref<Area | null>(null)
const busyId = ref<number | null>(null)

const generic = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'

async function load() {
  if (branchId.value === null) {
    rows.value = []
    loading.value = false
    error.value = ''
    return
  }
  loading.value = true
  error.value = ''
  try {
    rows.value = await fetchAreas(branchId.value)
  } catch (e) {
    error.value = generic(e)
  } finally {
    loading.value = false
  }
}

async function reload() {
  if (branchId.value === null) return
  try {
    rows.value = await fetchAreas(branchId.value)
  } catch (e) {
    problem.value = generic(e)
  }
}

function onSaved() {
  const created = dialog.value?.area === null
  dialog.value = null
  problem.value = ''
  notice.value = created ? 'Đã thêm khu vực.' : 'Đã lưu thay đổi.'
  void reload()
}

async function move(index: number, delta: number) {
  const target = index + delta
  if (branchId.value === null || busyId.value !== null) return
  if (target < 0 || target >= rows.value.length) return
  const next = [...rows.value]
  const [moved] = next.splice(index, 1)
  next.splice(target, 0, moved!)
  const previous = rows.value
  rows.value = next
  busyId.value = moved!.id
  problem.value = ''
  try {
    rows.value = await reorderAreas(
      branchId.value,
      next.map((a) => a.id),
    )
  } catch (e) {
    rows.value = previous
    problem.value = generic(e)
  } finally {
    busyId.value = null
  }
}

async function confirmDelete() {
  const a = confirming.value
  if (!a || branchId.value === null || busyId.value !== null) return
  busyId.value = a.id
  notice.value = ''
  problem.value = ''
  try {
    await deleteArea(branchId.value, a.id)
    notice.value = 'Đã xóa khu vực.'
    rows.value = rows.value.filter((r) => r.id !== a.id)
  } catch (e) {
    if (e instanceof ApiError && e.code === 'area_not_empty') {
      problem.value = 'Khu vực còn bàn, hãy chuyển hoặc xóa bàn trước.'
    } else {
      problem.value = generic(e)
      if (e instanceof ApiError && e.status === 404) void reload()
    }
  } finally {
    busyId.value = null
    confirming.value = null
  }
}

watch(branchId, load)
onMounted(load)
</script>

<template>
  <div class="sora-area-list">
    <div v-if="branchId === null" class="sora-area-list__state" data-testid="no-branch">
      <p>Chọn chi nhánh ở thanh trên để xem khu vực.</p>
    </div>

    <template v-else>
      <div class="sora-area-list__bar">
        <Button @click="dialog = { area: null }">Thêm khu vực</Button>
        <p v-if="notice" class="sora-area-list__notice" role="status">{{ notice }}</p>
      </div>
      <p v-if="problem" class="sora-area-list__problem" role="alert">{{ problem }}</p>

      <p v-if="loading" class="sora-area-list__state" role="status">Đang tải khu vực…</p>
      <div v-else-if="error" class="sora-area-list__state" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <div v-else-if="rows.length === 0" class="sora-area-list__state" data-testid="empty">
        <p>Chưa có khu vực nào. Hãy thêm khu vực đầu tiên.</p>
      </div>

      <ul v-else class="sora-area-list__items">
        <li
          v-for="(a, index) in rows"
          :key="a.id"
          class="sora-area-list__item"
          data-testid="area-row"
        >
          <strong class="sora-area-list__name">{{ a.name }}</strong>
          <div class="sora-area-list__actions">
            <Button
              variant="outline"
              size="sm"
              :disabled="busyId !== null || index === 0"
              aria-label="Đưa lên"
              @click="move(index, -1)"
            >
              ↑
            </Button>
            <Button
              variant="outline"
              size="sm"
              :disabled="busyId !== null || index === rows.length - 1"
              aria-label="Đưa xuống"
              @click="move(index, 1)"
            >
              ↓
            </Button>
            <Button variant="outline" size="sm" @click="dialog = { area: a }">Sửa</Button>
            <Button variant="outline" size="sm" :disabled="busyId !== null" @click="confirming = a">
              Xóa
            </Button>
          </div>
        </li>
      </ul>

      <AreaFormDialog
        v-if="dialog"
        :branch-id="branchId"
        :area="dialog.area"
        @saved="onSaved"
        @close="dialog = null"
      />

      <div v-if="confirming" class="sora-area-list__backdrop" @keydown.esc="confirming = null">
        <div class="sora-area-list__confirm" role="alertdialog" aria-modal="true">
          <p>Xóa khu vực "{{ confirming.name }}"? Khu vực còn bàn sẽ không xóa được.</p>
          <div class="sora-area-list__actions">
            <Button variant="outline" @click="confirming = null">Hủy</Button>
            <Button variant="destructive" :disabled="busyId !== null" @click="confirmDelete">
              Xóa
            </Button>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-area-list {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__bar {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  &__notice {
    margin: 0;
    color: var(--muted-foreground);
    font-size: 0.875rem;
  }

  &__problem {
    margin: 0;
    color: var(--destructive, #dc2626);
    font-size: 0.875rem;
  }

  &__state {
    padding: 1.5rem 0;
    text-align: center;
    color: var(--muted-foreground);
  }

  &__items {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  &__item {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    padding: 0.75rem 1rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
  }

  &__name {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  &__actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  &__backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 1rem;
    background: rgb(0 0 0 / 0.5);
  }

  &__confirm {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    width: 100%;
    max-width: 24rem;
    padding: 1rem;
    border-radius: var(--radius-lg);
    background: var(--background);
    color: var(--foreground);

    p {
      margin: 0;
    }
  }
}
</style>
