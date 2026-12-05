<script setup lang="ts">
import { CUSTOMER_FOOTER_ID, useFooterRegistration } from '@/layouts/useCustomerShell'

useFooterRegistration()
</script>

<template>
  <Teleport :to="`#${CUSTOMER_FOOTER_ID}`" defer>
    <slot />
  </Teleport>
</template>
