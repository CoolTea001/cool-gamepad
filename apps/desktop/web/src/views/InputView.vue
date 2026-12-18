<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted } from 'vue'
import { useApp } from '@/composables/useApp'
import type { FaceStyle, Pad } from '@/types/protocol'

const { state, setFastPoll } = useApp()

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

onMounted(() => setFastPoll('input', true))
onBeforeUnmount(() => setFastPoll('input', false))
</script>

<template>
  <div class="relative flex min-h-0 flex-1 overflow-hidden">
    <ControllerDiagram :pad="pad" :style="padStyle" :connected="connected" :device="snapshot?.device ?? null" />
  </div>
</template>
