<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { Button } from '@/components/ui/button'
import BranchFormDialog from '@/components/admin/BranchFormDialog.vue'
import BranchHoursDialog from '@/components/admin/BranchHoursDialog.vue'
import BranchSettingsDialog from '@/components/admin/BranchSettingsDialog.vue'
import { ApiError } from '@/lib/api'
import { fetchBranchList, pauseBranch, reopenBranch, statusLabel, type Branch } from '@/lib/branches'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const isOwner = computed(() => auth.user?.role === 'owner')

const rows = ref<Branch[]>([])
const loading = ref(true)
const error = ref('')
const notice = ref('')
/** `null` = đóng; `{ branch: null }` = thêm mới. */
const dialog = ref<{ branch: Branch | null } | null>(null)

async function load() {
  loading.value = true
  error.value = ''
  try {
    const list = await fetchBranchList()
    rows.value = [...list].sort((a, b) => a.name.localeCompare(b.name, 'vi'))
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  } finally {
    loading.value = false
  }
}

function onSaved() {
  const created = dialog.value?.branch === null
  dialog.value = null
  notice.value = created ? 'Đã thêm chi nhánh.' : 'Đã lưu thay đổi.'
  void load()
}

async function toggleStatus(b: Branch) {
  const pausing = b.status === 'active'
  if (pausing && !window.confirm(`Tạm đóng chi nhánh ${b.name}? Khách sẽ không quét QR để gọi món được.`)) return
  notice.value = ''
  try {
    await (pausing ? pauseBranch(b.id) : reopenBranch(b.id))
    notice.value = pausing ? 'Đã tạm đóng chi nhánh.' : 'Đã mở lại chi nhánh.'
    await load()
  } catch (e) {
    // 409 (còn phiên bàn mở, sai trạng thái) trả thông báo tiếng Việt từ máy chủ.
    notice.value = e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'
  }
}

const hoursFor = ref<Branch | null>(null)

function onHoursSaved() {
  hoursFor.value = null
  notice.value = 'Đã lưu giờ mở cửa.'
}

const settingsFor = ref<Branch | null>(null)

function onSettingsSaved() {
  settingsFor.value = null
  notice.value = 'Đã lưu cấu hình vận hành.'
}

onMounted(load)
</script>

<template>
  <div class="sora-branch-list">
    <div class="sora-branch-list__bar">
      <Button v-if="isOwner" @click="dialog = { branch: null }">Thêm chi nhánh</Button>
      <p v-if="notice" class="sora-branch-list__notice" role="status">{{ notice }}</p>
    </div>

    <p v-if="loading" class="sora-branch-list__state" role="status">Đang tải danh sách chi nhánh…</p>
    <div v-else-if="error" class="sora-branch-list__state" role="alert">
      <p>{{ error }}</p>
      <Button variant="outline" @click="load">Thử lại</Button>
    </div>
    <div v-else-if="rows.length === 0" class="sora-branch-list__state" data-testid="empty">
      <p>Chưa có chi nhánh nào.</p>
    </div>

    <ul v-else class="sora-branch-list__items">
      <li v-for="b in rows" :key="b.id" class="sora-branch-list__item" data-testid="branch-row">
        <div class="sora-branch-list__main">
          <strong class="sora-branch-list__name">{{ b.name }}</strong>
          <code class="sora-branch-list__code">{{ b.code }}</code>
          <span class="sora-branch-list__status">{{ statusLabel(b.status) }}</span>
        </div>
        <p class="sora-branch-list__meta">{{ b.address || 'Chưa có địa chỉ' }}</p>
        <p class="sora-branch-list__meta">{{ b.phone || 'Chưa có số điện thoại' }}</p>
        <div class="sora-branch-list__actions">
          <Button v-if="isOwner" variant="outline" size="sm" @click="dialog = { branch: b }">
            Sửa
          </Button>
          <Button
            v-if="isOwner && (b.status === 'active' || b.status === 'paused')"
            variant="outline"
            size="sm"
            data-testid="toggle-status"
            @click="toggleStatus(b)"
          >
            {{ b.status === 'active' ? 'Tạm đóng' : 'Mở lại' }}
          </Button>
          <Button variant="outline" size="sm" @click="hoursFor = b">Giờ mở cửa</Button>
          <Button variant="outline" size="sm" @click="settingsFor = b">Vận hành</Button>
        </div>
      </li>
    </ul>

    <BranchFormDialog
      v-if="dialog"
      :branch="dialog.branch"
      @saved="onSaved"
      @close="dialog = null"
    />
    <BranchHoursDialog
      v-if="hoursFor"
      :branch="hoursFor"
      :can-edit="isOwner"
      @saved="onHoursSaved"
      @close="hoursFor = null"
    />
    <BranchSettingsDialog
      v-if="settingsFor"
      :branch="settingsFor"
      :can-edit="isOwner"
      @saved="onSettingsSaved"
      @close="settingsFor = null"
    />
  </div>
</template>

<style scoped lang="scss">
.sora-branch-list {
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

  &__state {
    padding: 1.5rem 0;
    text-align: center;
    color: var(--muted-foreground);
  }

  &__items {
    display: grid;
    gap: 0.75rem;
    margin: 0;
    padding: 0;
    list-style: none;

    @media (min-width: 1024px) {
      grid-template-columns: repeat(2, 1fr);
    }
  }

  &__item {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.25rem;
    padding: 0.75rem 1rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
  }

  &__main {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }

  &__code {
    font-size: 0.8125rem;
    color: var(--muted-foreground);
  }

  &__actions {
    display: flex;
    gap: 0.5rem;
  }

  &__status {
    font-size: 0.75rem;
    padding: 0.125rem 0.5rem;
    border-radius: 999px;
    background: var(--muted);
  }

  &__meta {
    margin: 0;
    font-size: 0.875rem;
    color: var(--muted-foreground);
    overflow-wrap: anywhere;
  }
}
</style>
