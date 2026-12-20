<script setup lang="ts">
import { computed, ref } from 'vue'
import { Button } from '@/components/ui/button'
import { formatVnd } from '@/lib/format'
import type { LineSelection } from '@/lib/cartLine'
import type { MenuItem } from '@/lib/customerMenu'
import { NOTE_MAX, QTY_MAX, unitPrice, validateSelection } from '@/lib/itemDetail'
import type { OptionGroup } from '@/lib/customerMenu'

const props = defineProps<{ item: MenuItem }>()
const emit = defineEmits<{ close: []; add: [sel: LineSelection, qty: number] }>()

const chosen = ref<number[]>([])
const note = ref('')
const qty = ref(1)
const tried = ref(false)

const sel = computed<LineSelection>(() => ({
  itemId: props.item.id,
  variantId: null,
  toppingIds: chosen.value,
  note: note.value,
}))
const errors = computed(() => validateSelection(props.item, sel.value))
const total = computed(() => unitPrice(props.item, chosen.value) * qty.value)

/** Nhóm bắt buộc chọn đúng 1 → nút radio. */
const single = (g: OptionGroup) => g.min_select === 1 && g.max_select === 1
const picks = (g: OptionGroup) => g.options.filter((o) => chosen.value.includes(o.id)).length
function toggle(g: OptionGroup, id: number) {
  if (single(g)) {
    const others = chosen.value.filter((c) => !g.options.some((o) => o.id === c))
    chosen.value = [...others, id]
  } else {
    chosen.value = chosen.value.includes(id)
      ? chosen.value.filter((c) => c !== id)
      : [...chosen.value, id]
  }
}

function submit() {
  tried.value = true
  if (!errors.value.length) emit('add', { ...sel.value, note: note.value.trim() }, qty.value)
}
</script>

<template>
  <div class="sora-item-sheet" role="dialog" aria-modal="true" :aria-label="item.name">
    <div class="sora-item-sheet__panel">
      <h2 class="sora-item-sheet__title">{{ item.name }}</h2>
      <p v-if="item.description" class="sora-item-sheet__desc">{{ item.description }}</p>

      <fieldset v-for="g in item.option_groups ?? []" :key="g.id" class="sora-item-sheet__group">
        <legend>
          {{ g.name }}
          {{ single(g) ? '(bắt buộc)' : `(chọn ${g.min_select}–${g.max_select})` }}
        </legend>
        <label v-for="o in g.options" :key="o.id" class="sora-item-sheet__opt">
          <input
            :type="single(g) ? 'radio' : 'checkbox'"
            :name="`group-${g.id}`"
            :value="o.id"
            :checked="chosen.includes(o.id)"
            :disabled="
              !chosen.includes(o.id) && (o.sold_out || (!single(g) && picks(g) >= g.max_select))
            "
            @change="toggle(g, o.id)"
          />
          {{ o.name }}<span>+{{ formatVnd(o.price_delta) }}</span>
        </label>
      </fieldset>

      <label class="sora-item-sheet__note">
        Ghi chú
        <textarea
          v-model="note"
          rows="2"
          :maxlength="NOTE_MAX"
          placeholder="Ít cay, không hành..."
        />
        <small>{{ note.length }}/{{ NOTE_MAX }}</small>
      </label>

      <div class="sora-item-sheet__qty">
        <Button variant="outline" size="sm" aria-label="Giảm" :disabled="qty <= 1" @click="qty--">
          −
        </Button>
        <span data-test="qty">{{ qty }}</span>
        <Button
          variant="outline"
          size="sm"
          aria-label="Tăng"
          :disabled="qty >= QTY_MAX"
          @click="qty++"
        >
          +
        </Button>
      </div>

      <p v-for="e in tried ? errors : []" :key="e" class="sora-item-sheet__error" role="alert">
        {{ e }}
      </p>

      <div class="sora-item-sheet__actions">
        <Button variant="outline" @click="emit('close')">Đóng</Button>
        <Button data-test="add" @click="submit">Thêm vào giỏ · {{ formatVnd(total) }}</Button>
      </div>
    </div>
  </div>
</template>

<style scoped lang="scss">
.sora-item-sheet {
  position: fixed;
  inset: 0;
  z-index: 50;
  display: flex;
  align-items: flex-end;
  justify-content: center;
  background: rgb(0 0 0 / 0.5);

  &__panel {
    width: 100%;
    max-width: 420px;
    max-height: 90vh;
    overflow-y: auto;
    padding: 16px;
    border-radius: 16px 16px 0 0;
    background: var(--background);
  }

  &__title {
    font-size: 18px;
    font-weight: 600;
  }

  &__desc {
    font-size: 13px;
    color: var(--muted-foreground);
  }

  &__group {
    margin-top: 12px;
  }

  &__opt {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 0;

    span {
      margin-left: auto;
    }
  }

  &__note {
    display: block;
    margin-top: 12px;

    textarea {
      width: 100%;
      padding: 8px;
      border: 1px solid var(--border);
      border-radius: 8px;
    }
  }

  &__qty {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 16px;
    margin-top: 12px;
  }

  &__error {
    margin-top: 8px;
    font-size: 13px;
    color: var(--destructive);
  }

  &__actions {
    display: flex;
    gap: 8px;
    margin-top: 12px;

    button:last-child {
      flex: 1;
    }
  }
}
</style>
