<script setup lang="ts">
import { computed } from 'vue'
import { useDaemon } from '@/composables/useDaemon'

const { state } = useDaemon()

const banners = computed(() => {
  const snapshot = state.snapshot
  if (!snapshot) return []
  const items: {
    key: string
    color: 'error' | 'warning'
    icon: string
    title: string
    description: string
  }[] = []

  if (snapshot.error) {
    items.push({
      key: 'error',
      color: 'error',
      icon: 'i-lucide-circle-alert',
      title: 'Daemon 提示',
      description: snapshot.error,
    })
  }
  if (snapshot.inject_blocked) {
    items.push({
      key: 'inject-blocked',
      color: 'warning',
      icon: 'i-lucide-triangle-alert',
      title: '输入注入被拦截',
      description: 'Windows 拒绝了模拟输入。如果游戏以管理员身份运行，请使用相同权限运行 daemon。',
    })
  }
  if (snapshot.save_failed) {
    items.push({
      key: 'save-failed',
      color: 'warning',
      icon: 'i-lucide-triangle-alert',
      title: '映射未保存',
      description: '配置目录不可写。更改只在本次会话中生效。',
    })
  }
  return items
})
</script>

<template>
  <div v-if="banners.length" class="mb-4 flex flex-col gap-2">
    <UAlert
      v-for="banner in banners"
      :key="banner.key"
      :color="banner.color"
      :icon="banner.icon"
      :title="banner.title"
      :description="banner.description"
      variant="subtle"
    />
  </div>
</template>
