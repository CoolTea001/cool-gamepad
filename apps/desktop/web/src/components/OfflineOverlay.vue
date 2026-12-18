<script setup lang="ts">
import { useApp } from '@/composables/useApp'

const { state, kickPoll } = useApp()
</script>

<template>
  <div
    v-if="state.offline"
    class="fixed inset-0 z-[80] grid place-items-center bg-default/80 p-5 backdrop-blur-md"
    role="alertdialog"
    aria-modal="true"
    aria-labelledby="offline-title"
  >
    <div class="w-full max-w-[420px] rounded-lg border border-default bg-elevated p-7 text-center shadow-2xl">
      <BrandMark size="overlay" class="mx-auto mb-4 shadow-2xl" />
      <h2 id="offline-title" class="text-xl font-semibold tracking-tight text-highlighted">后台没有响应</h2>
      <p class="mt-2 text-[12.5px] leading-relaxed break-words text-muted">
        {{ state.offlineMessage || '配置窗口需要应用主进程。可以重试，或在托盘菜单里重新打开窗口。' }}
      </p>
      <div class="mt-5 flex items-center justify-center gap-2">
        <UButton color="primary" icon="i-lucide-refresh-cw" @click="kickPoll()">重试</UButton>
      </div>
    </div>
  </div>
</template>
