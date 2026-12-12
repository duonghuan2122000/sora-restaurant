<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { Button } from '@/components/ui/button'
import {
  attachGroup,
  describeSelect,
  detachGroup,
  fetchItemGroups,
  fetchOptionGroups,
  reorderItemGroups,
  type OptionGroup,
} from '@/lib/optionGroups'

const props = defineProps<{ itemId: number }>()

const attached = ref<OptionGroup[]>([])
const all = ref<OptionGroup[]>([])
const pick = ref<number | null>(null)
const busy = ref(false)
const error = ref('')
const free = computed(() => all.value.filter((g) => !attached.value.some((a) => a.id === g.id)))

/** Gọi API đổi nhóm; thành công thì cập nhật danh sách, lỗi thì hiện thông báo. */
async function run(fn: () => Promise<OptionGroup[] | void>) {
  if (busy.value) return
  busy.value = true
  error.value = ''
  try {
    const res = await fn()
    if (res) attached.value = res
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thực hiện được, vui lòng thử lại.'
  } finally {
    busy.value = false
  }
}

onMounted(() =>
  run(async () => {
    all.value = await fetchOptionGroups()
    return fetchItemGroups(props.itemId)
  }),
)

const add = () => pick.value !== null && run(async () => {
  const res = await attachGroup(props.itemId, pick.value as number)
  pick.value = null
  return res
})
const remove = (id: number) =>
  run(async () => {
    await detachGroup(props.itemId, id)
    attached.value = attached.value.filter((g) => g.id !== id)
  })
const move = (i: number, d: number) => {
  const ids = attached.value.map((g) => g.id)
  ;[ids[i], ids[i + d]] = [ids[i + d]!, ids[i]!]
  return run(() => reorderItemGroups(props.itemId, ids))
}
</script>

<template>
  <fieldset class="sora-item-groups" data-testid="item-groups">
    <legend>Nhóm tùy chọn</legend>
    <p v-if="attached.length === 0" class="sora-item-groups__hint">Món chưa gắn nhóm tùy chọn nào.</p>
    <ul v-else class="sora-item-groups__list">
      <li v-for="(g, i) in attached" :key="g.id" class="sora-item-groups__row" data-testid="attached-group">
        <span>{{ g.name }} <small>— {{ describeSelect(g) }}</small></span>
        <span class="sora-item-groups__btns">
          <Button type="button" size="sm" variant="outline" :disabled="busy || i === 0" aria-label="Lên" data-testid="up" @click="move(i, -1)">↑</Button>
          <Button type="button" size="sm" variant="outline" :disabled="busy || i === attached.length - 1" aria-label="Xuống" data-testid="down" @click="move(i, 1)">↓</Button>
          <Button type="button" size="sm" variant="outline" :disabled="busy" data-testid="detach" @click="remove(g.id)">Bỏ</Button>
        </span>
      </li>
    </ul>
    <div class="sora-item-groups__add">
      <select v-model="pick" name="option_group" aria-label="Chọn nhóm để gắn">
        <option :value="null" disabled>Chọn nhóm để gắn</option>
        <option v-for="g in free" :key="g.id" :value="g.id">{{ g.name }}</option>
      </select>
      <Button type="button" size="sm" :disabled="busy || pick === null" data-testid="attach" @click="add">Gắn</Button>
    </div>
    <p v-if="error" class="sora-item-groups__error" role="alert">{{ error }}</p>
  </fieldset>
</template>

<style scoped lang="scss">
.sora-item-groups {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  padding: 0.5rem 0.75rem;
  font-size: 0.875rem;

  &__list { margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 0.25rem; }
  &__row { display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; }
  &__btns { display: flex; gap: 0.25rem; }
  &__add { display: flex; gap: 0.5rem; select { flex: 1; min-width: 0; padding: 0.375rem; border: 1px solid var(--border); border-radius: var(--radius-md); background: var(--background); color: var(--foreground); } }
  &__hint { margin: 0; color: var(--muted-foreground); }
  &__error { margin: 0; color: var(--destructive, #dc2626); }
}
</style>
