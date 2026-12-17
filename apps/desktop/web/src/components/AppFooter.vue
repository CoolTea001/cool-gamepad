<script setup lang="ts">
import { computed } from 'vue'
import { useApp } from '@/composables/useApp'

const { state, status } = useApp()

const version = computed(() => `v${state.snapshot?.version ?? '—'}`)
const statusLine = computed(() => {
  if (status.value === 'offline') return '未连接'
  const snapshot = state.snapshot
  if (!snapshot) return '正在连接…'
  const mapping = snapshot.enabled ? '映射已开启' : '映射已暂停'
  return `后台运行中 · ${mapping} · ${snapshot.bindings.length} 条映射`
})
</script>

<template>
  <footer
    class="relative z-10 flex flex-wrap items-center justify-between gap-x-4 gap-y-1 border-t border-default px-6 py-3 font-mono text-[10.5px] tracking-wide text-dimmed max-[760px]:px-4"
  >
    <span>Cool Gamepad {{ version }}</span>
    <span>{{ statusLine }}</span>
  </footer>
</template>
