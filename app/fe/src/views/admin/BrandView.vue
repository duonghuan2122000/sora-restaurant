<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { Button } from '@/components/ui/button'
import FieldError from '@/components/FieldError.vue'
import ImageUploader from '@/components/ImageUploader.vue'
import { fetchBrand, saveBrand, validateBrand, type Brand } from '@/lib/brand'
import { useFormErrors } from '@/lib/formErrors'

const FALLBACK_COLOR = '#d4380d'
const COLOR_PATTERN = /^#[0-9a-fA-F]{6}$/
const empty = (): Brand => ({ name: '', logo_url: '', cover_url: '', brand_color: '' })

const form = useFormErrors()
const loading = ref(true)
const loadError = ref('')
const busy = ref(false)
const saved = ref(false)
const draft = reactive<Brand>(empty())
const original = ref<Brand>(empty())

const dirty = computed(() =>
  (Object.keys(draft) as (keyof Brand)[]).some((k) => draft[k] !== original.value[k]),
)
const pickerColor = computed(() =>
  COLOR_PATTERN.test(draft.brand_color) ? draft.brand_color : FALLBACK_COLOR,
)
const previewStyle = computed(() => ({
  '--sora-brand-color': COLOR_PATTERN.test(draft.brand_color) ? draft.brand_color : 'transparent',
}))

function apply(brand: Brand) {
  Object.assign(draft, brand)
  original.value = { ...brand }
}

async function load() {
  loading.value = true
  loadError.value = ''
  form.clear()
  try {
    apply(await fetchBrand())
  } catch (error) {
    form.setFromError(error)
    loadError.value = form.message.value
  } finally {
    loading.value = false
  }
}

function touch(field: keyof Brand) {
  saved.value = false
  form.clearField(field)
}

function setColor(event: Event) {
  draft.brand_color = (event.target as HTMLInputElement).value
  touch('brand_color')
}

function setImage(field: 'logo_url' | 'cover_url', url: string | null) {
  draft[field] = url ?? ''
  touch(field)
}

async function submit() {
  if (busy.value || !dirty.value) return
  form.clear()
  saved.value = false
  const problems = validateBrand(draft)
  if (Object.keys(problems).length > 0) {
    Object.assign(form.errors, problems)
    return
  }
  busy.value = true
  try {
    apply(await saveBrand(draft))
    saved.value = true
  } catch (error) {
    form.setFromError(error)
  } finally {
    busy.value = false
  }
}

onMounted(load)
</script>

<template>
  <div class="sora-brand">
    <p v-if="loading" class="sora-brand__state" role="status">Đang tải thông tin thương hiệu…</p>
    <div v-else-if="loadError" class="sora-brand__state" role="alert">
      <p>{{ loadError }}</p>
      <Button variant="outline" @click="load">Thử lại</Button>
    </div>

    <template v-else>
      <form class="sora-brand__form" novalidate @submit.prevent="submit">
        <div class="sora-brand__field">
          <label for="sora-brand-name">Tên thương hiệu</label>
          <input
            id="sora-brand-name"
            v-model="draft.name"
            class="sora-brand__input"
            type="text"
            @input="touch('name')"
          />
          <FieldError :errors="form.all('name')" />
        </div>

        <div class="sora-brand__field">
          <label for="sora-brand-color">Màu chủ đạo</label>
          <div class="sora-brand__color">
            <input
              class="sora-brand__swatch"
              type="color"
              aria-label="Chọn màu chủ đạo"
              :value="pickerColor"
              @input="setColor"
            />
            <input
              id="sora-brand-color"
              v-model="draft.brand_color"
              class="sora-brand__input"
              type="text"
              placeholder="#RRGGBB"
              @input="touch('brand_color')"
            />
          </div>
          <FieldError :errors="form.all('brand_color')" />
        </div>

        <div class="sora-brand__field">
          <ImageUploader
            purpose="logo"
            :model-value="draft.logo_url || null"
            @update:model-value="(u) => setImage('logo_url', u)"
          />
          <FieldError :errors="form.all('logo_url')" />
        </div>

        <div class="sora-brand__field">
          <ImageUploader
            purpose="cover"
            :model-value="draft.cover_url || null"
            @update:model-value="(u) => setImage('cover_url', u)"
          />
          <FieldError :errors="form.all('cover_url')" />
        </div>

        <p v-if="form.message.value" class="sora-brand__error" role="alert">
          {{ form.message.value }}
        </p>
        <p v-if="saved" class="sora-brand__saved" role="status">Đã lưu thông tin thương hiệu.</p>

        <Button type="submit" :disabled="busy || !dirty">{{ busy ? 'Đang lưu…' : 'Lưu' }}</Button>
      </form>

      <section class="sora-brand__preview" :style="previewStyle" aria-label="Xem trước">
        <div class="sora-brand__cover" data-testid="preview-cover">
          <img v-if="draft.cover_url" :src="draft.cover_url" alt="Ảnh bìa" />
        </div>
        <div class="sora-brand__identity">
          <img v-if="draft.logo_url" class="sora-brand__logo" :src="draft.logo_url" alt="Logo" />
          <strong class="sora-brand__title">{{ draft.name || 'Tên thương hiệu' }}</strong>
        </div>
        <div class="sora-brand__bar" data-testid="preview-bar" />
      </section>
    </template>
  </div>
</template>

<style scoped lang="scss">
.sora-brand {
  display: grid;
  gap: 1.5rem;
  max-width: 64rem;

  @media (min-width: 1024px) {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    align-items: start;
  }

  &__state {
    grid-column: 1 / -1;
    color: var(--muted-foreground);
  }

  &__form {
    display: flex;
    flex-direction: column;
    gap: 1rem;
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

  &__color {
    display: flex;
    gap: 0.5rem;
  }

  &__swatch {
    width: 2.75rem;
    height: 2.5rem;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: none;
  }

  &__error {
    color: var(--destructive);
    font-size: 0.875rem;
  }

  &__saved {
    font-size: 0.875rem;
  }

  &__preview {
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--card);
  }

  &__cover {
    aspect-ratio: 3 / 1;
    background: var(--muted);

    img {
      width: 100%;
      height: 100%;
      object-fit: cover;
    }
  }

  &__identity {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.75rem 1rem;
  }

  &__logo {
    width: 3rem;
    height: 3rem;
    border-radius: var(--radius-md);
    object-fit: cover;
  }

  &__title {
    font-size: 1.125rem;
  }

  &__bar {
    height: 0.5rem;
    background: var(--sora-brand-color);
  }
}
</style>
