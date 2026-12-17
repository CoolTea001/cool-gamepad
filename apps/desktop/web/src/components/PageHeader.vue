<script setup lang="ts">
defineProps<{
  kicker: string
  title: string
  lede?: string
}>()
</script>

<template>
  <div class="mb-5 flex flex-wrap items-end justify-between gap-4">
    <div class="min-w-0">
      <p class="mb-2 font-mono text-[10.5px] tracking-[0.18em] text-primary uppercase">{{ kicker }}</p>
      <h1 class="text-[clamp(1.75rem,3vw,2.35rem)] leading-[1.08] font-semibold tracking-[-0.02em] text-highlighted">
        {{ title }}
      </h1>
      <p v-if="lede" class="mt-2.5 max-w-[62ch] text-[13px] leading-relaxed text-muted">{{ lede }}</p>
    </div>
    <div v-if="$slots.actions" class="flex shrink-0 flex-wrap items-center gap-2">
      <slot name="actions" />
    </div>
  </div>
</template>
