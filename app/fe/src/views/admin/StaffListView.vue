<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { Button } from '@/components/ui/button'
import StaffConfirmDialog from '@/components/admin/StaffConfirmDialog.vue'
import StaffFormDialog from '@/components/admin/StaffFormDialog.vue'
import StaffPasswordDialog from '@/components/admin/StaffPasswordDialog.vue'
import { ApiError } from '@/lib/api'
import { useAuthStore } from '@/stores/auth'
import {
  FILTER_ROLES,
  canManage,
  setStaffActive,
  ROLE_LABELS,
  emptyFilters,
  fetchBranches,
  fetchStaff,
  type ActiveFilter,
  type BranchOption,
  type StaffMember,
} from '@/lib/staff'

const SEARCH_DELAY = 300

const auth = useAuthStore()
const actorRole = computed<'owner' | 'manager'>(() =>
  auth.user?.role === 'owner' ? 'owner' : 'manager',
)
type Dialog =
  | { kind: 'form'; member: StaffMember | null }
  | { kind: 'toggle'; member: StaffMember }
  | { kind: 'password'; member: StaffMember }
const dialog = ref<Dialog | null>(null)
const notice = ref('')

const filters = reactive(emptyFilters())
const search = ref('')
const rows = ref<StaffMember[]>([])
const total = ref(0)
const perPage = ref(20)
const branches = ref<BranchOption[]>([])
const loading = ref(true)
const error = ref('')
let seq = 0
let timer: ReturnType<typeof setTimeout> | undefined

const pages = computed(() => Math.max(1, Math.ceil(total.value / perPage.value)))
const filtered = computed(
  () => filters.role !== '' || filters.branch !== '' || filters.active !== '' || filters.q !== '',
)

async function load() {
  const mine = ++seq
  loading.value = true
  error.value = ''
  try {
    const result = await fetchStaff(filters)
    if (mine !== seq) return
    rows.value = result.data
    total.value = result.total
    perPage.value = result.per_page || 20
  } catch (e) {
    if (mine !== seq) return
    error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    if (mine === seq) loading.value = false
  }
}

function changed() {
  filters.page = 1
  void load()
}

function onSearch() {
  clearTimeout(timer)
  timer = setTimeout(() => {
    filters.q = search.value.trim()
    changed()
  }, SEARCH_DELAY)
}

function reset() {
  clearTimeout(timer)
  Object.assign(filters, emptyFilters())
  search.value = ''
  void load()
}

function go(page: number) {
  filters.page = page
  void load()
}

function closeDialog() {
  dialog.value = null
}

function onSaved(created: boolean) {
  closeDialog()
  notice.value = created ? 'Đã thêm nhân viên.' : 'Đã lưu thay đổi.'
  void load()
}

async function toggle(member: StaffMember) {
  const updated = await setStaffActive(member.id, !member.active)
  const i = rows.value.findIndex((r) => r.id === member.id)
  if (i >= 0) rows.value[i] = updated
}

async function toggleCurrent() {
  if (dialog.value?.kind === 'toggle') await toggle(dialog.value.member)
}

function onToggled(member: StaffMember) {
  closeDialog()
  notice.value = member.active ? 'Đã khóa tài khoản.' : 'Đã mở khóa tài khoản.'
}

function onPasswordDone() {
  closeDialog()
  notice.value = 'Đã đặt lại mật khẩu.'
}

function branchLabel(m: StaffMember): string {
  return m.branches.map((b) => (b.station ? `${b.name} (${b.station})` : b.name)).join(', ')
}

onMounted(async () => {
  void load()
  try {
    branches.value = await fetchBranches()
  } catch {
    // Không đổ được ô lọc chi nhánh: vẫn dùng được các bộ lọc khác.
  }
})
onBeforeUnmount(() => clearTimeout(timer))

const activeOptions: { value: ActiveFilter; label: string }[] = [
  { value: '', label: 'Mọi trạng thái' },
  { value: 'true', label: 'Đang hoạt động' },
  { value: 'false', label: 'Đã khóa' },
]
</script>

<template>
  <div class="sora-staff">
    <form class="sora-staff__filters" role="search" @submit.prevent="changed">
      <input
        v-model="search"
        class="sora-staff__input"
        type="search"
        aria-label="Tìm nhân viên"
        placeholder="Tìm theo tên, email, điện thoại"
        @input="onSearch"
      />
      <select
        v-model="filters.role"
        class="sora-staff__input"
        aria-label="Lọc theo vai trò"
        @change="changed"
      >
        <option value="">Mọi vai trò</option>
        <option v-for="r in FILTER_ROLES" :key="r" :value="r">{{ ROLE_LABELS[r] }}</option>
      </select>
      <select
        v-model="filters.branch"
        class="sora-staff__input"
        aria-label="Lọc theo chi nhánh"
        @change="changed"
      >
        <option value="">Mọi chi nhánh</option>
        <option v-for="b in branches" :key="b.id" :value="b.id">{{ b.name }}</option>
      </select>
      <select
        v-model="filters.active"
        class="sora-staff__input"
        aria-label="Lọc theo trạng thái"
        @change="changed"
      >
        <option v-for="o in activeOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
      </select>
    </form>

    <div class="sora-staff__bar">
      <Button @click="dialog = { kind: 'form', member: null }">Thêm nhân viên</Button>
      <p v-if="notice" class="sora-staff__notice" role="status">{{ notice }}</p>
    </div>

    <p v-if="loading" class="sora-staff__state" role="status">Đang tải danh sách nhân viên…</p>
    <div v-else-if="error" class="sora-staff__state" role="alert">
      <p>{{ error }}</p>
      <Button variant="outline" @click="load">Thử lại</Button>
    </div>
    <div v-else-if="rows.length === 0" class="sora-staff__state" data-testid="empty">
      <p>Không có nhân viên phù hợp.</p>
      <Button v-if="filtered" variant="outline" @click="reset">Xóa bộ lọc</Button>
    </div>

    <template v-else>
      <p class="sora-staff__total">{{ total }} nhân viên</p>
      <ul class="sora-staff__list">
        <li v-for="m in rows" :key="m.id" class="sora-staff__row" data-testid="staff-row">
          <div class="sora-staff__main">
            <strong class="sora-staff__name">{{ m.name }}</strong>
            <span class="sora-staff__role">{{ ROLE_LABELS[m.role] }}</span>
          </div>
          <div class="sora-staff__branches">{{ branchLabel(m) || '—' }}</div>
          <div class="sora-staff__contact">
            <span v-if="m.email">{{ m.email }}</span>
            <span v-if="m.phone">{{ m.phone }}</span>
          </div>
          <span class="sora-staff__badge" :class="{ 'sora-staff__badge--locked': !m.active }">{{
            m.active ? 'Hoạt động' : 'Đã khóa'
          }}</span>
          <div v-if="canManage(auth.user, m)" class="sora-staff__actions">
            <Button size="sm" variant="outline" @click="dialog = { kind: 'form', member: m }"
              >Sửa</Button
            >
            <Button size="sm" variant="outline" @click="dialog = { kind: 'toggle', member: m }">{{
              m.active ? 'Khóa' : 'Mở khóa'
            }}</Button>
            <Button size="sm" variant="outline" @click="dialog = { kind: 'password', member: m }"
              >Đặt lại mật khẩu</Button
            >
          </div>
        </li>
      </ul>
      <nav v-if="pages > 1" class="sora-staff__pager" aria-label="Phân trang">
        <Button variant="outline" :disabled="filters.page <= 1" @click="go(filters.page - 1)"
          >Trước</Button
        >
        <span>Trang {{ filters.page }} / {{ pages }}</span>
        <Button variant="outline" :disabled="filters.page >= pages" @click="go(filters.page + 1)"
          >Sau</Button
        >
      </nav>
    </template>

    <StaffFormDialog
      v-if="dialog?.kind === 'form'"
      :member="dialog.member"
      :branches="branches"
      :actor-role="actorRole"
      @saved="onSaved(dialog.member === null)"
      @close="closeDialog"
    />
    <StaffConfirmDialog
      v-else-if="dialog?.kind === 'toggle'"
      :title="dialog.member.active ? 'Khóa tài khoản' : 'Mở khóa tài khoản'"
      :message="
        dialog.member.active
          ? `Khóa tài khoản của ${dialog.member.name}? Người này sẽ không đăng nhập được.`
          : `Mở khóa tài khoản của ${dialog.member.name}?`
      "
      :confirm-label="dialog.member.active ? 'Khóa' : 'Mở khóa'"
      :action="toggleCurrent"
      @done="onToggled(dialog.member)"
      @close="closeDialog"
    />
    <StaffPasswordDialog
      v-else-if="dialog?.kind === 'password'"
      :member="dialog.member"
      @done="onPasswordDone"
      @close="closeDialog"
    />
  </div>
</template>

<style scoped lang="scss">
.sora-staff {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  max-width: 64rem;

  &__filters {
    display: grid;
    gap: 0.5rem;

    @media (min-width: 768px) {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    @media (min-width: 1280px) {
      grid-template-columns: 2fr 1fr 1fr 1fr;
    }
  }

  &__input {
    width: 100%;
    padding: 0.5rem 0.75rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--background);
    color: var(--foreground);
  }

  &__bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem;
  }

  &__notice {
    margin: 0;
    font-size: 0.875rem;
    color: var(--muted-foreground);
  }

  &__actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin-top: 0.25rem;

    @media (min-width: 768px) {
      grid-column: 1 / -1;
      margin-top: 0;
    }
  }

  &__state {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.5rem;
    color: var(--muted-foreground);
  }

  &__total {
    font-size: 0.875rem;
    color: var(--muted-foreground);
  }

  &__list {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  &__row {
    display: grid;
    gap: 0.25rem;
    padding: 0.75rem 1rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--card);
    font-size: 0.875rem;
    overflow-wrap: anywhere;

    @media (min-width: 768px) {
      grid-template-columns: 1.5fr 1.5fr 1.5fr auto;
      align-items: center;
      gap: 1rem;
    }
  }

  &__main {
    display: flex;
    flex-direction: column;
  }

  &__role {
    color: var(--muted-foreground);
  }

  &__contact {
    display: flex;
    flex-direction: column;
  }

  &__badge {
    justify-self: start;
    padding: 0.125rem 0.5rem;
    border-radius: 999px;
    background: var(--muted);
    font-size: 0.75rem;

    &--locked {
      background: var(--destructive);
      color: #fff;
    }
  }

  &__pager {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    font-size: 0.875rem;
  }
}
</style>
