<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { ApiError } from '@/lib/api'
import { Button } from '@/components/ui/button'
import CategoryBar from '@/components/customer/CategoryBar.vue'
import MenuHeader from '@/components/customer/MenuHeader.vue'
import MenuItemList from '@/components/customer/MenuItemList.vue'
import {
  fetchBranchMenu,
  fakeMenuHeader,
  type BranchMenu,
  type MenuHeader as MenuHeaderData,
} from '@/lib/customerMenu'
import { matchesQuery } from '@/lib/searchText'
import { useCustomerSubtitle } from '@/layouts/useCustomerShell'
import { useEcho } from '@/composables/useEcho'
import { useResyncOnReconnect } from '@/composables/useResyncOnReconnect'

const route = useRoute()
const code = computed(() => String(route.params.branchCode ?? ''))

const menu = ref<BranchMenu | null>(null)
const loading = ref(true)
const error = ref<{ code: string; message: string } | null>(null)
const query = ref('')
const activeId = ref<number | null>(null)

/** Thông báo thân thiện theo mã lỗi D-09; mã khác dùng thông báo của API. */
const errorMessages: Record<string, string> = {
  branch_unavailable: 'Quán đang tạm nghỉ, hiện chưa mở cửa. Xin lỗi vì sự bất tiện này.',
  invalid_branch_code: 'Mã QR không còn hiệu lực, vui lòng gọi nhân viên để được hỗ trợ.',
}

const header = computed<MenuHeaderData>(() => ({
  ...fakeMenuHeader,
  branch: menu.value ? { name: menu.value.branch.name } : fakeMenuHeader.branch,
  table: { name: '' },
}))
const errorTitle = computed(() =>
  error.value?.code === 'branch_unavailable' ? 'Quán đang tạm nghỉ' : 'Chưa xem được thực đơn',
)

useCustomerSubtitle(() => (menu.value ? `${menu.value.branch.name} · Chỉ xem thực đơn` : ''))

// Danh mục rỗng không hiện; lọc theo tên món bỏ dấu như menu khách tại bàn.
const categories = computed(() =>
  (menu.value?.categories ?? [])
    .map((c) => ({ ...c, items: c.items.filter((i) => matchesQuery(i.name, query.value)) }))
    .filter((c) => c.items.length > 0),
)

const sectionId = (id: number) => `sora-branch-cat-${id}`
function goTo(id: number) {
  activeId.value = id
  document.getElementById(sectionId(id))?.scrollIntoView({ behavior: 'smooth', block: 'start' })
}

async function load() {
  loading.value = true
  error.value = null
  try {
    menu.value = await fetchBranchMenu(code.value)
    activeId.value = menu.value.categories[0]?.id ?? null
  } catch (e) {
    menu.value = null
    error.value =
      e instanceof ApiError
        ? { code: e.code, message: errorMessages[e.code] ?? e.message }
        : { code: 'unknown_error', message: 'Đã có lỗi xảy ra, vui lòng thử lại.' }
  } finally {
    loading.value = false
  }
}

// RT-08 (BR-01): nghe kênh công khai `branch.{id}.menu`, hết món/đổi giá thì cập nhật ngay.
const { echo } = useEcho()
let channel = ''
let latest = 0

/** Tải lại ngầm: giữ nguyên ô tìm và vị trí cuộn; lỗi mạng thì giữ menu cũ. */
async function refresh() {
  const seq = ++latest
  try {
    const next = await fetchBranchMenu(code.value)
    if (seq === latest) menu.value = next
  } catch (e) {
    // Chi nhánh tạm đóng / mã hết hiệu lực: tải lại để hiện đúng thông báo.
    if (seq === latest && e instanceof ApiError && e.code in errorMessages) await load()
  }
}

onMounted(async () => {
  await load()
  if (!menu.value) return
  channel = `branch.${menu.value.branch.id}.menu`
  echo.channel(channel).listen('.MenuChanged', refresh)
})
onUnmounted(() => {
  latest++
  if (channel) echo.leaveChannel(channel)
})
useResyncOnReconnect(() => {
  if (channel) void refresh()
})
</script>

<template>
  <section class="sora-branch-menu">
    <p v-if="loading" class="sora-branch-menu__state" role="status">Đang tải thực đơn…</p>
    <div v-else-if="error" class="sora-branch-menu__state" role="alert">
      <h1 class="sora-branch-menu__title">{{ errorTitle }}</h1>
      <p class="sora-branch-menu__message">{{ error.message }}</p>
      <Button variant="outline" @click="load">Thử lại</Button>
    </div>
    <template v-else-if="menu">
      <MenuHeader :header="header" />
      <p class="sora-branch-menu__note" role="note">
        Chỉ xem thực đơn — quét mã QR tại bàn để gọi món.
      </p>
      <input
        v-model="query"
        type="search"
        class="sora-branch-menu__search"
        placeholder="Tìm món (vd. bun bo)"
        aria-label="Tìm món"
      />
      <CategoryBar :categories="categories" :model-value="activeId" @select="goTo" />
      <p v-if="!categories.length" class="sora-branch-menu__empty">Không tìm thấy món phù hợp.</p>
      <section
        v-for="c in categories"
        :id="sectionId(c.id)"
        :key="c.id"
        class="sora-branch-menu__cat"
      >
        <h2 class="sora-branch-menu__cat-title">{{ c.name }}</h2>
        <MenuItemList :items="c.items" :branch-open="false" />
      </section>
    </template>
  </section>
</template>

<style scoped lang="scss">
.sora-branch-menu {
  &__state {
    padding: 48px 0;
    text-align: center;
  }

  &__title {
    font-size: 18px;
    font-weight: 600;
  }

  &__message {
    margin: 8px 0 16px;
    color: var(--muted-foreground);
    font-size: 14px;
  }

  &__note {
    margin-top: 8px;
    padding: 8px 10px;
    border-radius: 8px;
    background: var(--muted);
    color: var(--muted-foreground);
    font-size: 13px;
  }

  &__cat {
    scroll-margin-top: 52px; // chừa chỗ cho thanh danh mục dính
  }

  &__search {
    width: 100%;
    margin-top: 10px;
    padding: 8px 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
  }

  &__empty {
    margin-top: 24px;
    text-align: center;
    color: var(--muted-foreground);
  }

  &__cat-title {
    margin-top: 14px;
    font-size: 18px;
    font-weight: 600;
  }
}
</style>
