<script setup lang="ts">
import { computed } from 'vue'
import { useApp } from '@/composables/useApp'

const { state } = useApp()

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

  if (!snapshot.inject_available) {
    items.push({
      key: 'permission',
      color: 'error',
      icon: 'i-lucide-shield-alert',
      title: '还没有输入控制权限',
      description:
        'Cool Gamepad 需要系统授权才能模拟键鼠输入。macOS 请在“系统设置 → 隐私与安全性 → 辅助功能”中允许本应用，然后重新打开窗口。',
    })
  } else if (snapshot.inject_blocked) {
    items.push({
      key: 'inject-blocked',
      color: 'warning',
      icon: 'i-lucide-triangle-alert',
      title: '输入注入被拦截',
      description: snapshot.inject_error
        ? `系统拒绝了模拟输入：${snapshot.inject_error}。如果目标程序以管理员身份运行，请用相同权限启动本应用。`
        : '系统拒绝了模拟输入。如果目标程序以管理员身份运行，请用相同权限启动本应用。',
    })
  }
  if (snapshot.error) {
    items.push({
      key: 'error',
      color: 'error',
      icon: 'i-lucide-circle-alert',
      title: '运行提示',
      description: snapshot.error,
    })
  }
  if (snapshot.save_failed) {
    items.push({
      key: 'save-failed',
      color: 'warning',
      icon: 'i-lucide-triangle-alert',
      title: '映射未保存',
      description: '配置目录不可写。更改只在本次运行中生效。',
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
