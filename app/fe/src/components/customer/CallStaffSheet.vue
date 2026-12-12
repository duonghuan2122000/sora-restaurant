<script setup lang="ts">
import { ref } from 'vue'
import { Button } from '@/components/ui/button'
import {
  NOTE_MAX,
  requestOptions,
  sendServiceRequest,
  serviceRequestError,
  type RequestType,
} from '@/lib/serviceRequests'

const props = defineProps<{ token: string }>()
const emit = defineEmits<{ close: [] }>()

const note = ref('')
const sending = ref<RequestType | null>(null)
const message = ref<{ ok: boolean; text: string } | null>(null)

async function send(type: RequestType) {
  if (sending.value) return
  sending.value = type
  message.value = null
  try {
    await sendServiceRequest(props.token, type, type === 'other' ? note.value : undefined)
    message.value = { ok: true, text: 'Đã gửi yêu cầu, nhân viên sẽ tới ngay.' }
    if (type === 'other') note.value = ''
  } catch (e) {
    message.value = { ok: false, text: serviceRequestError(e) }
  } finally {
    sending.value = null
  }
}
</script>

<template>
  <div class="sora-call-staff" role="dialog" aria-modal="true" aria-label="Gọi nhân viên">
    <div class="sora-call-staff__panel">
      <h2 class="sora-call-staff__title">Gọi nhân viên</h2>
      <Button
        v-for="o in requestOptions.filter((r) => r.type !== 'other')"
        :key="o.type"
        variant="outline"
        :disabled="sending !== null"
        @click="send(o.type)"
      >
        {{ o.label }}
      </Button>
      <label class="sora-call-staff__note">
        Khác (ghi chú)
        <textarea v-model="note" :maxlength="NOTE_MAX" rows="2" placeholder="Bạn cần gì?" />
      </label>
      <Button variant="outline" :disabled="sending !== null || !note.trim()" @click="send('other')">
        Gửi yêu cầu khác
      </Button>
      <p v-if="message" class="sora-call-staff__msg" :class="{ 'sora-call-staff__msg--error': !message.ok }" role="alert">
        {{ message.text }}
      </p>
      <Button @click="emit('close')">Đóng</Button>
    </div>
  </div>
</template>

<style scoped lang="scss">
.sora-call-staff {
  position: fixed;
  inset: 0;
  z-index: 50;
  display: flex;
  align-items: flex-end;
  justify-content: center;
  background: rgb(0 0 0 / 40%);

  &__panel {
    display: flex;
    flex-direction: column;
    gap: 8px;
    width: 100%;
    max-width: 420px;
    padding: 16px;
    border-radius: 12px 12px 0 0;
    background: var(--background);
  }

  &__title {
    font-size: 18px;
    font-weight: 600;
  }

  &__note {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 14px;

    textarea {
      padding: 8px 12px;
      border: 1px solid var(--border);
      border-radius: 8px;
    }
  }

  &__msg {
    font-size: 14px;
    color: var(--muted-foreground);

    &--error {
      color: var(--destructive);
    }
  }
}
</style>
