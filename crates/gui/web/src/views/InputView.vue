<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted } from 'vue'
import { useDaemon } from '@/composables/useDaemon'
import { formatTime, sourceText } from '@/lib/labels'
import type { FaceStyle, Pad } from '@/types/protocol'

const { state, setFastPoll } = useDaemon()

const DISCONNECTED_PAD: Pad = {
  connected: false,
  buttons: 0,
  lt: 0,
  rt: 0,
  lx: 0,
  ly: 0,
  rx: 0,
  ry: 0,
}

const snapshot = computed(() => state.snapshot)
const pad = computed<Pad>(() => snapshot.value?.pad ?? DISCONNECTED_PAD)
const connected = computed(() => Boolean(snapshot.value?.pad.connected))
const padStyle = computed<FaceStyle>(() => snapshot.value?.style ?? 'xbox')
const logs = computed(() => snapshot.value?.log ?? [])

onMounted(() => setFastPoll('input', true))
onBeforeUnmount(() => setFastPoll('input', false))
</script>

<template>
  <div class="relative flex min-h-0 flex-1 overflow-hidden">
    <ControllerDiagram :pad="pad" :style="padStyle" :connected="connected" />

    <aside
      class="input-events pointer-events-none absolute right-5 bottom-4 z-10 flex w-[min(20rem,calc(100%-2.5rem))] flex-col items-end gap-1.5 text-right max-[620px]:right-3 max-[620px]:bottom-3 max-[620px]:w-[min(18rem,calc(100%-1.5rem))]"
      aria-label="最近事件"
    >
      <p class="font-mono text-[9.5px] tracking-[0.14em] text-dimmed">最近事件</p>
      <p v-if="!logs.length" class="text-[11px] leading-relaxed text-dimmed">
        按下按键或移动摇杆，事件会显示在这里。
      </p>
      <div v-else class="flex w-full flex-col gap-0.5">
        <p
          v-for="(row, index) in logs"
          :key="`${row.at_ms}-${index}`"
          class="grid w-full grid-cols-[4.6rem_5rem_minmax(0,1fr)] items-baseline gap-x-2 text-[11px] leading-[1.45]"
        >
          <span class="text-right font-mono text-[9.5px] tabular-nums text-dimmed">{{ formatTime(row.at_ms) }}</span>
          <span class="truncate text-right font-medium text-highlighted">{{ sourceText(row.label) }}</span>
          <span class="truncate text-right text-muted">{{ row.detail }}</span>
        </p>
      </div>
    </aside>
  </div>
</template>

<style scoped>
.input-events {
  text-shadow: 0 1px 2px oklch(0 0 0 / 0.65);
}
</style>
