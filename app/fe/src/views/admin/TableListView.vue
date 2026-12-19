<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Button } from '@/components/ui/button'
import TableBulkDialog from '@/components/admin/TableBulkDialog.vue'
import { ApiError } from '@/lib/api'
import { fetchAreas, type Area } from '@/lib/areas'
import { fetchBrand } from '@/lib/brand'
import { downloadQr } from '@/lib/qr'
import { printStandees } from '@/lib/standee'
import { branchQrUrl, fetchTables, qrUrl, rotateTableQr, type Table } from '@/lib/tables'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const branchId = computed(() => auth.currentBranch?.id ?? null)

const areas = ref<Area[]>([])
const tables = ref<Table[]>([])
const loading = ref(true)
const error = ref('')
const notice = ref('')
const dialogOpen = ref(false)
const rotating = ref<number | null>(null)

const tableQrUrl = (t: Table) =>
  qrUrl(window.location.origin, auth.currentBranch?.code ?? '', t.qr_token)

async function download(t: Table, format: 'png' | 'svg') {
  error.value = ''
  try {
    await downloadQr(tableQrUrl(t), t.name, format)
  } catch (e) {
    error.value = generic(e)
  }
}

/** D-09: tải QR chung của chi nhánh đang chọn (chỉ xem menu). */
async function downloadBranchQr(format: 'png' | 'svg') {
  error.value = ''
  const branch = auth.currentBranch
  if (!branch) return
  try {
    await downloadQr(branchQrUrl(window.location.origin, branch.code), 'chi-nhanh', format)
  } catch (e) {
    error.value = generic(e)
  }
}

async function printAll() {
  error.value = ''
  const active = tables.value.filter((t) => t.active)
  try {
    const brand = await fetchBrand().catch(() => null)
    await printStandees(
      {
        brandName: brand?.name ?? '',
        logoUrl: brand?.logo_url ?? '',
        branchName: auth.currentBranch?.name ?? '',
      },
      active.map((t) => ({ tableName: t.name, url: tableQrUrl(t) })),
    )
  } catch (e) {
    error.value = e instanceof Error && e.message === 'popup-blocked'
      ? 'Trình duyệt chặn cửa sổ in, hãy cho phép popup.'
      : generic(e)
  }
}

async function rotate(t: Table) {
  if (branchId.value === null || rotating.value !== null) return
  if (!window.confirm(`Đổi QR bàn ${t.name}? QR cũ hết hiệu lực ngay, cần in lại QR mới.`)) return
  rotating.value = t.id
  notice.value = ''
  try {
    const fresh = await rotateTableQr(branchId.value, t.id)
    tables.value = tables.value.map((x) => (x.id === t.id ? { ...x, ...fresh } : x))
    notice.value = `Đã đổi QR bàn ${t.name}. Hãy tải và in lại.`
  } catch (e) {
    notice.value = generic(e)
  } finally {
    rotating.value = null
  }
}

/** Nhóm bàn theo khu vực, giữ thứ tự khu vực của server. */
const groups = computed(() =>
  areas.value.map((a) => ({
    area: a,
    tables: tables.value.filter((t) => t.area_id === a.id),
  })),
)

const generic = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'

async function load() {
  if (branchId.value === null) {
    areas.value = []
    tables.value = []
    loading.value = false
    error.value = ''
    return
  }
  loading.value = true
  error.value = ''
  try {
    const [a, t] = await Promise.all([fetchAreas(branchId.value), fetchTables(branchId.value)])
    areas.value = a
    tables.value = t
  } catch (e) {
    error.value = generic(e)
  } finally {
    loading.value = false
  }
}

function onSaved(created: Table[]) {
  dialogOpen.value = false
  notice.value = `Đã tạo ${created.length} bàn.`
  void load()
}

watch(branchId, load)
onMounted(load)
</script>

<template>
  <div class="sora-table-list">
    <div v-if="branchId === null" class="sora-table-list__state" data-testid="no-branch">
      <p>Chọn chi nhánh ở thanh trên để xem bàn.</p>
    </div>

    <template v-else>
      <div class="sora-table-list__bar">
        <Button :disabled="areas.length === 0 || loading" @click="dialogOpen = true">
          Tạo hàng loạt
        </Button>
        <Button
          variant="outline"
          :disabled="tables.length === 0 || loading"
          data-testid="print-standee"
          @click="printAll"
        >
          In standee A6
        </Button>
        <Button
          variant="outline"
          :disabled="loading"
          data-testid="download-branch-qr-png"
          @click="downloadBranchQr('png')"
        >
          Tải QR chi nhánh PNG
        </Button>
        <Button
          variant="outline"
          :disabled="loading"
          data-testid="download-branch-qr-svg"
          @click="downloadBranchQr('svg')"
        >
          Tải QR chi nhánh SVG
        </Button>
        <p v-if="notice" class="sora-table-list__notice" role="status">{{ notice }}</p>
      </div>

      <p v-if="loading" class="sora-table-list__state" role="status">Đang tải bàn…</p>
      <div v-else-if="error" class="sora-table-list__state" role="alert">
        <p>{{ error }}</p>
        <Button variant="outline" @click="load">Thử lại</Button>
      </div>
      <div v-else-if="areas.length === 0" class="sora-table-list__state" data-testid="no-area">
        <p>Chi nhánh chưa có khu vực. Hãy tạo khu vực trước ở mục Khu vực.</p>
      </div>
      <div v-else-if="tables.length === 0" class="sora-table-list__state" data-testid="empty">
        <p>Chưa có bàn nào. Hãy tạo hàng loạt để bắt đầu.</p>
      </div>

      <template v-else>
        <section
          v-for="g in groups"
          :key="g.area.id"
          class="sora-table-list__group"
          data-testid="area-group"
        >
          <h2 class="sora-table-list__area">{{ g.area.name }}</h2>
          <ul class="sora-table-list__items">
            <li
              v-for="t in g.tables"
              :key="t.id"
              class="sora-table-list__item"
              data-testid="table-row"
            >
              <strong>{{ t.name }}</strong>
              <span class="sora-table-list__meta">{{ t.seats }} ghế</span>
              <span v-if="!t.active" class="sora-table-list__off">Tắt</span>
              <div class="sora-table-list__actions">
                <Button size="sm" variant="outline" @click="download(t, 'png')">Tải PNG</Button>
                <Button size="sm" variant="outline" @click="download(t, 'svg')">Tải SVG</Button>
                <Button
                  size="sm"
                  variant="outline"
                  :disabled="rotating !== null"
                  data-testid="rotate-qr"
                  @click="rotate(t)"
                >
                  Đổi QR
                </Button>
              </div>
            </li>
          </ul>
        </section>
      </template>

      <TableBulkDialog
        v-if="dialogOpen"
        :branch-id="branchId"
        :areas="areas"
        @saved="onSaved"
        @close="dialogOpen = false"
      />
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-table-list {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem;
  }

  &__notice {
    font-size: 0.875rem;
    color: var(--muted-foreground);
  }

  &__state {
    padding: 2rem 0;
    text-align: center;
    color: var(--muted-foreground);
  }

  &__group {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  &__area {
    font-size: 1rem;
    font-weight: 600;
  }

  &__items {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.5rem;
    list-style: none;
    padding: 0;

    @media (min-width: 820px) {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }

    @media (min-width: 1280px) {
      grid-template-columns: repeat(6, minmax(0, 1fr));
    }
  }

  &__item {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    padding: 0.5rem 0.75rem;
  }

  &__meta {
    font-size: 0.75rem;
    color: var(--muted-foreground);
  }

  &__actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem;
    margin-top: 0.25rem;
  }

  &__off {
    font-size: 0.75rem;
    color: var(--destructive);
  }
}
</style>
