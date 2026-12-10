<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import { fetchCategories, type Category } from '@/lib/categories'
import { fetchMenuItems, type MenuItem } from '@/lib/menuItems'
import { emptyBulkInput, submitBulkPrice, validateBulk, type BulkResult } from '@/lib/bulkPrice'
import { formatVnd } from '@/lib/format'
import { useFormErrors } from '@/lib/formErrors'

const form = useFormErrors()
const input = reactive(emptyBulkInput())
const categories = ref<Category[]>([])
const items = ref<MenuItem[]>([])
const loading = ref(true)
const loadError = ref('')
const busy = ref(false)
const preview = ref<BulkResult | null>(null)
const applied = ref(false)

const canApply = computed(
  () => !!preview.value && !applied.value && preview.value.changes.length > 0 && !busy.value,
)

async function load() {
  loading.value = true
  loadError.value = ''
  try {
    ;[categories.value, items.value] = await Promise.all([fetchCategories(), fetchMenuItems()])
  } catch (error) {
    form.setFromError(error)
    loadError.value = form.message.value
  } finally {
    loading.value = false
  }
}

/** Sửa bất kỳ ô nào làm bản xem trước cũ không còn đúng. */
function touch(field: string) {
  preview.value = null
  applied.value = false
  form.clearField(field)
}

async function run(apply: boolean) {
  if (busy.value) return
  form.clear()
  const problems = validateBulk(input)
  if (Object.keys(problems).length > 0) {
    Object.assign(form.errors, problems)
    return
  }
  busy.value = true
  try {
    preview.value = await submitBulkPrice(input, apply)
    applied.value = apply
  } catch (error) {
    form.setFromError(error)
  } finally {
    busy.value = false
  }
}

onMounted(load)
</script>

<template>
  <div class="sora-bulk">
    <p v-if="loading" class="sora-bulk__state" role="status">Đang tải…</p>
    <div v-else-if="loadError" class="sora-bulk__state" role="alert">
      <p>{{ loadError }}</p>
      <Button variant="outline" @click="load">Thử lại</Button>
    </div>

    <template v-else>
      <form class="sora-bulk__form" novalidate @submit.prevent="run(false)">
        <div class="sora-bulk__field">
          <label for="sora-bulk-mode">Cách điều chỉnh</label>
          <select
            id="sora-bulk-mode"
            v-model="input.mode"
            class="sora-bulk__input"
            @change="touch('value')"
          >
            <option value="percent">Theo phần trăm (%)</option>
            <option value="amount">Theo số tiền (đ)</option>
          </select>
        </div>

        <div class="sora-bulk__field">
          <label for="sora-bulk-value">Giá trị (âm để giảm)</label>
          <input
            id="sora-bulk-value"
            v-model="input.value"
            class="sora-bulk__input"
            type="text"
            inputmode="decimal"
            placeholder="Ví dụ 10 hoặc -5000"
            @input="touch('value')"
          />
          <FieldError :errors="form.all('value')" />
        </div>

        <div class="sora-bulk__field">
          <label for="sora-bulk-scope">Phạm vi</label>
          <select
            id="sora-bulk-scope"
            v-model="input.scope"
            class="sora-bulk__input"
            @change="touch('scope')"
          >
            <option value="all">Tất cả món</option>
            <option value="category">Một danh mục</option>
            <option value="items">Chọn món</option>
          </select>
        </div>

        <div v-if="input.scope === 'category'" class="sora-bulk__field">
          <label for="sora-bulk-category">Danh mục</label>
          <select
            id="sora-bulk-category"
            v-model="input.category_id"
            class="sora-bulk__input"
            @change="touch('scope')"
          >
            <option :value="null">— Chọn danh mục —</option>
            <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.name }}</option>
          </select>
        </div>

        <fieldset v-if="input.scope === 'items'" class="sora-bulk__items">
          <legend>Chọn món</legend>
          <label v-for="i in items" :key="i.id" class="sora-bulk__item">
            <input v-model="input.item_ids" type="checkbox" :value="i.id" @change="touch('scope')" />
            {{ i.name }} ({{ formatVnd(i.price) }})
          </label>
        </fieldset>
        <FieldError :errors="form.all('scope')" />

        <p v-if="form.message.value" class="sora-bulk__error" role="alert">
          {{ form.message.value }}
        </p>

        <div class="sora-bulk__actions">
          <Button type="submit" variant="outline" :disabled="busy">Xem trước</Button>
          <Button type="button" :disabled="!canApply" @click="run(true)">Áp dụng</Button>
        </div>
      </form>

      <section v-if="preview" class="sora-bulk__result" aria-label="Kết quả">
        <p v-if="applied" role="status">Đã áp dụng cho {{ preview.changes.length }} món.</p>
        <p v-else-if="preview.changes.length === 0" role="status">Không có món nào đổi giá.</p>
        <table v-if="preview.changes.length > 0" class="sora-bulk__table">
          <thead>
            <tr>
              <th>Món</th>
              <th>Giá cũ</th>
              <th>Giá mới</th>
              <th>Giữ giá chi nhánh</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="c in preview.changes" :key="c.item_id">
              <td>{{ c.name }}</td>
              <td>{{ formatVnd(c.old_price) }}</td>
              <td>{{ formatVnd(c.new_price) }}</td>
              <td>{{ c.kept_branches > 0 ? `${c.kept_branches} chi nhánh` : '—' }}</td>
            </tr>
          </tbody>
        </table>
        <div v-if="preview.skipped.length > 0" class="sora-bulk__skipped">
          <strong>Bỏ qua ({{ preview.skipped.length }})</strong>
          <ul>
            <li v-for="s in preview.skipped" :key="s.item_id">{{ s.name }}: {{ s.reason }}</li>
          </ul>
        </div>
      </section>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-bulk {
  display: grid;
  gap: 1.5rem;
  max-width: 64rem;

  &__state {
    color: var(--muted-foreground);
  }

  &__form {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    max-width: 28rem;
  }

  &__field {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
    font-size: 0.875rem;
  }

  &__input {
    width: 100%;
    padding: 0.5rem 0.75rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--background);
    color: var(--foreground);
  }

  &__items {
    max-height: 14rem;
    overflow-y: auto;
    padding: 0.5rem 0.75rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    font-size: 0.875rem;
  }

  &__item {
    display: flex;
    gap: 0.5rem;
    padding: 0.25rem 0;
  }

  &__actions {
    display: flex;
    gap: 0.5rem;
  }

  &__error {
    color: var(--destructive);
    font-size: 0.875rem;
  }

  &__result {
    overflow-x: auto;
    font-size: 0.875rem;
  }

  &__table {
    width: 100%;
    border-collapse: collapse;

    th,
    td {
      padding: 0.5rem;
      border-bottom: 1px solid var(--border);
      text-align: left;
    }
  }

  &__skipped {
    margin-top: 1rem;
    color: var(--muted-foreground);
  }
}
</style>
