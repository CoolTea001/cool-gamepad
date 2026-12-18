<script setup lang="ts">
import logoUrl from '@/assets/brand/cool-gamepad.webp'

withDefaults(
  defineProps<{
    size?: 'sidebar' | 'overlay'
  }>(),
  { size: 'sidebar' }
)

const sizeClasses = {
  sidebar: 'size-9 rounded-[10px]',
  overlay: 'size-16 rounded-[18px]',
} as const
</script>

<template>
  <img
    :src="logoUrl"
    alt=""
    width="360"
    height="360"
    draggable="false"
    class="block shrink-0 select-none object-cover"
    :class="sizeClasses[size]"
  />
</template>
