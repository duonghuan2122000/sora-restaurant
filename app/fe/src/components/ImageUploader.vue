<script setup lang="ts">
// Ô tải ảnh dùng chung: chọn/kéo thả, xem trước, tiến độ, lỗi, thử lại, xóa (N-23).
import { computed, onBeforeUnmount, ref } from 'vue'
import { ApiError } from '@/lib/api'
import FieldError from '@/components/FieldError.vue'
import {
  UploadAbortedError,
  uploadImage,
  validateImage,
  type UploadedImage,
  type UploadPurpose,
} from '@/lib/imageUpload'

const props = defineProps<{
  purpose: UploadPurpose
  modelValue?: string | null
  disabled?: boolean
  label?: string
}>()

const emit = defineEmits<{
  'update:modelValue': [url: string | null]
  uploaded: [image: UploadedImage]
}>()

type Status = 'idle' | 'uploading' | 'done' | 'error'

const DEFAULT_LABELS: Record<UploadPurpose, string> = {
  logo: 'Logo',
  cover: 'Ảnh bìa',
  item: 'Ảnh món',
}

const input = ref<HTMLInputElement | null>(null)
const status = ref<Status>('idle')
const progress = ref(0)
const errors = ref<string[]>([])
const previewUrl = ref<string | null>(null)
const dragging = ref(false)
let lastFile: File | null = null
let controller: AbortController | null = null

const shownUrl = computed(() => previewUrl.value ?? props.modelValue ?? null)
const title = computed(() => props.label ?? DEFAULT_LABELS[props.purpose])
const busy = computed(() => status.value === 'uploading')

function revokePreview() {
  if (previewUrl.value) URL.revokeObjectURL(previewUrl.value)
  previewUrl.value = null
}

function openPicker() {
  if (!props.disabled) input.value?.click()
}

function collectErrors(e: unknown): string[] {
  if (e instanceof ApiError) {
    const fields = Object.values(e.errors).flat()
    return fields.length > 0 ? fields : [e.message]
  }
  return ['Đã có lỗi xảy ra, vui lòng thử lại.']
}

async function start(file: File) {
  controller?.abort()
  controller = new AbortController()
  const mine = controller
  status.value = 'uploading'
  progress.value = 0
  errors.value = []
  lastFile = file
  try {
    const image = await uploadImage(file, props.purpose, {
      signal: mine.signal,
      onProgress: (p) => {
        if (controller === mine) progress.value = p
      },
    })
    if (controller !== mine) return
    status.value = 'done'
    revokePreview()
    emit('update:modelValue', image.url)
    emit('uploaded', image)
  } catch (e) {
    if (controller !== mine || e instanceof UploadAbortedError) return
    status.value = 'error'
    errors.value = collectErrors(e)
  }
}

function pick(file: File | undefined) {
  if (!file || props.disabled) return
  const problem = validateImage(file)
  if (problem) {
    controller?.abort()
    controller = null
    revokePreview()
    lastFile = null
    status.value = 'error'
    errors.value = [problem]
    return
  }
  revokePreview()
  previewUrl.value = URL.createObjectURL(file)
  void start(file)
}

function onChange(event: Event) {
  const el = event.target as HTMLInputElement
  pick(el.files?.[0])
  el.value = ''
}

function onDrop(event: DragEvent) {
  dragging.value = false
  pick(event.dataTransfer?.files?.[0])
}

function retry() {
  if (lastFile && !props.disabled) void start(lastFile)
}

function remove() {
  if (props.disabled) return
  controller?.abort()
  controller = null
  revokePreview()
  lastFile = null
  status.value = 'idle'
  progress.value = 0
  errors.value = []
  emit('update:modelValue', null)
}

onBeforeUnmount(() => {
  controller?.abort()
  revokePreview()
})
</script>

<template>
  <div
    class="sora-image-uploader"
    :class="[
      `sora-image-uploader--${purpose}`,
      {
        'sora-image-uploader--dragging': dragging,
        'sora-image-uploader--disabled': disabled,
        [`sora-image-uploader--${status}`]: true,
      },
    ]"
  >
    <p class="sora-image-uploader__label">{{ title }}</p>
    <div
      class="sora-image-uploader__frame"
      role="button"
      :tabindex="disabled ? -1 : 0"
      :aria-disabled="disabled ? 'true' : undefined"
      :aria-label="`Chọn ${title.toLowerCase()}`"
      @click="openPicker"
      @keydown.enter.prevent="openPicker"
      @keydown.space.prevent="openPicker"
      @dragover.prevent="dragging = !disabled"
      @dragleave="dragging = false"
      @drop.prevent="onDrop"
    >
      <img v-if="shownUrl" class="sora-image-uploader__image" :src="shownUrl" :alt="title" />
      <span v-else class="sora-image-uploader__hint">
        Bấm hoặc kéo thả ảnh vào đây<br />
        <small>JPG, PNG, WebP, tối đa 5 MB</small>
      </span>
      <div
        v-if="busy"
        class="sora-image-uploader__progress"
        role="progressbar"
        aria-valuemin="0"
        aria-valuemax="100"
        :aria-valuenow="progress"
      >
        <div class="sora-image-uploader__bar" :style="{ width: `${progress}%` }" />
        <span class="sora-image-uploader__percent">{{ progress }}%</span>
      </div>
    </div>
    <input
      ref="input"
      class="sora-image-uploader__input"
      type="file"
      accept="image/jpeg,image/png,image/webp"
      :disabled="disabled"
      tabindex="-1"
      @change="onChange"
    />
    <p v-if="status === 'done'" class="sora-image-uploader__status" role="status">
      Đã tải ảnh xong.
    </p>
    <FieldError :errors="errors" />
    <div class="sora-image-uploader__actions">
      <button
        v-if="status === 'error' && lastFile"
        type="button"
        class="sora-image-uploader__btn"
        :disabled="disabled"
        @click="retry"
      >
        Thử lại
      </button>
      <button
        v-if="shownUrl || busy"
        type="button"
        class="sora-image-uploader__btn"
        :disabled="disabled"
        @click="remove"
      >
        {{ busy ? 'Hủy' : 'Xóa ảnh' }}
      </button>
    </div>
  </div>
</template>

<style scoped lang="scss">
.sora-image-uploader {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  width: 100%;

  &__label {
    margin: 0;
    font-size: 0.875rem;
    font-weight: 500;
  }

  &__frame {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    overflow: hidden;
    border: 2px dashed var(--border, #d4d4d4);
    border-radius: 0.5rem;
    cursor: pointer;
    aspect-ratio: 4 / 3;
    background: var(--muted, #f5f5f5);

    &:focus-visible {
      outline: 2px solid var(--ring, #737373);
      outline-offset: 2px;
    }
  }

  &--logo &__frame {
    aspect-ratio: 1 / 1;
    max-width: 12rem;
  }

  &--cover &__frame {
    aspect-ratio: 16 / 9;
  }

  &--item &__frame {
    aspect-ratio: 4 / 3;
  }

  &--dragging &__frame {
    border-color: var(--ring, #737373);
  }

  &--disabled &__frame {
    cursor: not-allowed;
    opacity: 0.6;
  }

  &__image {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  &__hint {
    padding: 0.5rem;
    text-align: center;
    font-size: 0.875rem;
    color: var(--muted-foreground, #737373);
  }

  &__progress {
    position: absolute;
    inset: auto 0 0 0;
    height: 1.5rem;
    background: rgb(0 0 0 / 0.45);
  }

  &__bar {
    height: 100%;
    background: var(--primary, #171717);
    transition: width 0.15s;
  }

  &__percent {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.75rem;
    color: #fff;
  }

  &__input {
    display: none;
  }

  &__status {
    margin: 0;
    font-size: 0.875rem;
    color: var(--muted-foreground, #737373);
  }

  &__actions {
    display: flex;
    gap: 0.5rem;
  }

  &__btn {
    padding: 0.25rem 0.75rem;
    border: 1px solid var(--border, #d4d4d4);
    border-radius: 0.375rem;
    background: transparent;
    font-size: 0.875rem;
    cursor: pointer;

    &:disabled {
      cursor: not-allowed;
      opacity: 0.6;
    }
  }
}
</style>
