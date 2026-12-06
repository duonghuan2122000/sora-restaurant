<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { Button } from '@/components/ui/button'
import OptionFormDialog from '@/components/admin/OptionFormDialog.vue'
import { ApiError } from '@/lib/api'
import { formatVnd } from '@/lib/format'
import {
  deleteGroup,
  deleteOption,
  describeSelect,
  fetchOptionGroups,
  reorderOptions,
  setOptionSoldOut,
  type Option,
  type OptionGroup,
} from '@/lib/optionGroups'

const rows = ref<OptionGroup[]>([])
const loading = ref(true)
const error = ref('')
const notice = ref('')
const problem = ref('')
const busy = ref(false)
type Dialog =
  | { mode: 'group'; group: OptionGroup | null }
  | { mode: 'option'; group: OptionGroup; option: Option | null }
const dialog = ref<Dialog | null>(null)
const confirming = ref<{ group: OptionGroup; option?: Option } | null>(null)

const generic = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Đã có lỗi xảy ra, vui lòng thử lại.'

async function load() {
  loading.value = true
  error.value = ''
  try {
    rows.value = await fetchOptionGroups()
  } catch (e) {
    error.value = generic(e)
  } finally {
    loading.value = false
  }
}

async function reload() {
  try {
    rows.value = await fetchOptionGroups()
  } catch (e) {
    problem.value = generic(e)
  }
}

/** Chạy một thao tác ghi: khóa nút, báo lỗi, tải lại danh sách cho khớp máy chủ. */
async function act(okMessage: string, fn: () => Promise<unknown>) {
  if (busy.value) return
  busy.value = true
  notice.value = ''
  problem.value = ''
  try {
    await fn()
    notice.value = okMessage
  } catch (e) {
    problem.value = generic(e)
  } finally {
    busy.value = false
    await reload()
  }
}

function onSaved() {
  dialog.value = null
  problem.value = ''
  notice.value = 'Đã lưu thay đổi.'
  void reload()
}

const toggleSoldOut = (g: OptionGroup, o: Option) =>
  act(o.sold_out ? 'Đã mở bán lại.' : 'Đã đánh dấu hết hàng.', () =>
    setOptionSoldOut(g.id, o.id, !o.sold_out),
  )

function move(g: OptionGroup, index: number, delta: number) {
  const ids = g.options.map((o) => o.id)
  const [id] = ids.splice(index, 1)
  ids.splice(index + delta, 0, id!)
  return act('Đã đổi thứ tự.', () => reorderOptions(g.id, ids))
}

async function confirmDelete() {
  const c = confirming.value
  if (!c) return
  await act(c.option ? 'Đã xóa lựa chọn.' : 'Đã xóa nhóm.', () =>
    c.option ? deleteOption(c.group.id, c.option.id) : deleteGroup(c.group.id),
  )
  confirming.value = null
}

onMounted(load)
</script>

<template>
  <div class="sora-option-groups">
    <div class="sora-option-groups__bar">
      <Button @click="dialog = { mode: 'group', group: null }">Thêm nhóm tùy chọn</Button>
      <p v-if="notice" class="sora-option-groups__notice" role="status">{{ notice }}</p>
    </div>
    <p v-if="problem" class="sora-option-groups__problem" role="alert">{{ problem }}</p>

    <p v-if="loading" class="sora-option-groups__state" role="status">Đang tải nhóm tùy chọn…</p>
    <div v-else-if="error" class="sora-option-groups__state" role="alert">
      <p>{{ error }}</p>
      <Button variant="outline" @click="load">Thử lại</Button>
    </div>
    <div v-else-if="rows.length === 0" class="sora-option-groups__state" data-testid="empty">
      <p>Chưa có nhóm tùy chọn nào.</p>
    </div>

    <ul v-else class="sora-option-groups__items">
      <li v-for="g in rows" :key="g.id" class="sora-option-groups__group" data-testid="group-row">
        <div class="sora-option-groups__head">
          <div>
            <strong>{{ g.name }}</strong>
            <p class="sora-option-groups__meta">{{ describeSelect(g) }}</p>
          </div>
          <div class="sora-option-groups__actions">
            <Button variant="outline" size="sm" @click="dialog = { mode: 'group', group: g }">Sửa nhóm</Button>
            <Button variant="outline" size="sm" :disabled="busy" @click="confirming = { group: g }">Xóa nhóm</Button>
          </div>
        </div>

        <p v-if="g.options.length === 0" class="sora-option-groups__meta">Chưa có lựa chọn.</p>
        <ul v-else class="sora-option-groups__options">
          <li
            v-for="(o, i) in g.options"
            :key="o.id"
            class="sora-option-groups__option"
            :class="{ 'sora-option-groups__option--sold': o.sold_out }"
            data-testid="option-row"
          >
            <span class="sora-option-groups__name">{{ o.name }}</span>
            <span class="sora-option-groups__meta">+{{ formatVnd(o.price_delta) }}</span>
            <span v-if="o.sold_out" class="sora-option-groups__badge">Hết hàng</span>
            <span class="sora-option-groups__actions">
              <Button variant="outline" size="sm" :disabled="busy || i === 0" aria-label="Lên" @click="move(g, i, -1)">↑</Button>
              <Button variant="outline" size="sm" :disabled="busy || i === g.options.length - 1" aria-label="Xuống" @click="move(g, i, 1)">↓</Button>
              <Button variant="outline" size="sm" :disabled="busy" @click="toggleSoldOut(g, o)">
                {{ o.sold_out ? 'Còn hàng' : 'Hết hàng' }}
              </Button>
              <Button variant="outline" size="sm" @click="dialog = { mode: 'option', group: g, option: o }">Sửa</Button>
              <Button variant="outline" size="sm" :disabled="busy" @click="confirming = { group: g, option: o }">Xóa</Button>
            </span>
          </li>
        </ul>
        <div>
          <Button variant="outline" size="sm" @click="dialog = { mode: 'option', group: g, option: null }">Thêm lựa chọn</Button>
        </div>
      </li>
    </ul>

    <OptionFormDialog
      v-if="dialog"
      :mode="dialog.mode"
      :group="dialog.group"
      :option="dialog.mode === 'option' ? dialog.option : null"
      @saved="onSaved"
      @close="dialog = null"
    />

    <div v-if="confirming" class="sora-option-groups__backdrop" @keydown.esc="confirming = null">
      <div class="sora-option-groups__confirm" role="alertdialog" aria-modal="true">
        <p v-if="confirming.option">Xóa lựa chọn "{{ confirming.option.name }}"?</p>
        <p v-else>Xóa nhóm "{{ confirming.group.name }}" cùng toàn bộ lựa chọn bên trong?</p>
        <div class="sora-option-groups__actions">
          <Button variant="outline" @click="confirming = null">Hủy</Button>
          <Button variant="destructive" :disabled="busy" @click="confirmDelete">Xóa</Button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped lang="scss">
.sora-option-groups {
  display: flex;
  flex-direction: column;
  gap: 1rem;

  &__bar {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  &__notice,
  &__meta {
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

  &__items,
  &__options {
    display: grid;
    gap: 0.75rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  &__items {
    @media (min-width: 1280px) {
      grid-template-columns: repeat(2, 1fr);
    }
  }

  &__group {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    padding: 0.75rem 1rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
  }

  &__head {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;

    @media (min-width: 768px) {
      flex-direction: row;
      align-items: flex-start;
      justify-content: space-between;
    }
  }

  &__option {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    padding-top: 0.5rem;
    border-top: 1px solid var(--border);

    &--sold {
      opacity: 0.75;
    }
  }

  &__name {
    font-weight: 500;
  }

  &__badge {
    font-size: 0.75rem;
    padding: 0.125rem 0.5rem;
    border-radius: 999px;
    background: var(--muted);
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
