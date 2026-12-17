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
      <div class="mx-auto mb-4 grid size-14 place-items-center rounded-lg bg-primary/10 text-primary">
        <svg viewBox="0 0 48 48" class="size-8" aria-hidden="true">
          <path
            d="M15 14h18c5 0 9 3 10.5 8L47 30c1.6 5-2.4 9-7 7l-8-5c-1-0.6-2-0.8-3-0.8H19c-1 0-2 0.2-3 0.8l-8 5c-4.6 2-8.6-2-7-7l3.5-8C6 17 10 14 15 14Z"
            fill="currentColor"
          />
          <circle cx="17" cy="24" r="4.2" fill="var(--ui-bg)" />
          <circle cx="30" cy="24" r="4.2" fill="var(--ui-bg)" />
        </svg>
      </div>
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
