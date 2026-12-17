<script setup lang="ts">
import { computed, ref } from 'vue'
import { useToast } from '@nuxt/ui/composables'
import { useApp } from '@/composables/useApp'
import { setEnabled as setEnabledCommand } from '@/lib/tauri'
import { errorText } from '@/lib/labels'

const { state, status, command } = useApp()
const toast = useToast()
const busy = ref(false)

const snapshot = computed(() => state.snapshot)
const enabled = computed(() => Boolean(snapshot.value?.enabled))
const chipLabel = computed(() => {
  if (status.value === 'offline') return '未连接'
  if (status.value === 'online') return `运行中 · v${snapshot.value?.version ?? '—'}`
  return '连接中…'
})
const chipClass = computed(() => {
  if (status.value === 'offline') return 'border-error/30 bg-error/10 text-error'
  if (status.value === 'online') return 'border-default bg-elevated/50 text-highlighted'
  return 'border-default bg-elevated/25 text-muted'
})
const dotClass = computed(() => {
  if (status.value === 'offline') return 'bg-error'
  if (status.value === 'online') return 'bg-primary shadow-[0_0_8px_var(--ui-primary)]'
  return 'animate-pulse bg-[var(--ui-text-dimmed)]'
})
const masterLabel = computed(() => {
  if (!snapshot.value) return '映射开关'
  return enabled.value ? '映射已开启' : '映射已暂停'
})

async function onToggle(value: boolean) {
  if (!snapshot.value || busy.value) return
  busy.value = true
  try {
    await command(() => setEnabledCommand(value))
  } catch (error) {
    toast.add({
      title: '切换映射失败',
      description: errorText(error),
      color: 'error',
      icon: 'i-lucide-triangle-alert',
    })
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <header
    class="sticky top-0 z-20 flex h-14 items-center justify-between gap-3 border-b border-default bg-default/80 px-6 backdrop-blur-md max-[760px]:h-auto max-[760px]:flex-wrap max-[760px]:px-4 max-[760px]:py-2.5"
  >
    <span
      class="inline-flex min-w-0 items-center gap-2 rounded-md border px-2.5 py-1.5 font-mono text-[11px] tracking-wide"
      :class="chipClass"
    >
      <span class="size-1.5 shrink-0 rounded-full" :class="dotClass" aria-hidden="true" />
      <span class="truncate">{{ chipLabel }}</span>
    </span>

    <div class="flex items-center gap-3">
      <span class="text-xs text-muted max-[380px]:hidden">{{ masterLabel }}</span>
      <USwitch
        :model-value="enabled"
        :disabled="!snapshot || state.offline || busy"
        :loading="busy"
        color="primary"
        aria-label="启用或暂停全部映射"
        @update:model-value="onToggle"
      />
    </div>
  </header>
</template>
