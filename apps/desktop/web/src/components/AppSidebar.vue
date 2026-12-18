<script setup lang="ts">
import { computed, ref } from 'vue'
import { useToast } from '@nuxt/ui/composables'
import { useApp } from '@/composables/useApp'
import { setEnabled as setEnabledCommand } from '@/lib/tauri'
import { errorText } from '@/lib/labels'

const navItems = [
  { to: '/input', label: '输入检测', icon: 'i-lucide-activity' },
  { to: '/mappings', label: '输入映射', icon: 'i-lucide-arrow-left-right' },
  { to: '/test', label: '模拟手柄', icon: 'i-lucide-flask-conical' },
]

const settingsItem = { to: '/settings', label: '设置', icon: 'i-lucide-settings' }

const { state, command } = useApp()
const toast = useToast()
const busy = ref(false)

const snapshot = computed(() => state.snapshot)
const enabled = computed(() => Boolean(snapshot.value?.enabled))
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
  <aside
    class="sticky top-0 z-30 flex h-dvh flex-col gap-5 border-r border-default bg-elevated/20 px-3 py-4 max-[820px]:static max-[820px]:h-auto max-[820px]:flex-row max-[820px]:items-center max-[820px]:gap-2 max-[820px]:border-r-0 max-[820px]:border-b max-[820px]:px-4 max-[820px]:py-2.5"
    aria-label="侧边栏"
  >
    <RouterLink
      to="/mappings"
      class="flex items-center gap-2.5 rounded-md px-2 py-1 max-[820px]:px-0"
      aria-label="Cool Gamepad"
    >
      <BrandMark class="shadow-[0_2px_10px_rgba(0,0,0,0.28)]" />
      <span class="truncate text-[15px] font-semibold tracking-tight text-highlighted max-[360px]:hidden">
        Cool Gamepad
      </span>
    </RouterLink>

    <nav class="flex flex-col gap-1 max-[820px]:flex-row max-[820px]:items-center" aria-label="主导航">
      <RouterLink
        v-for="item in navItems"
        :key="item.to"
        v-slot="{ href, navigate, isActive }"
        :to="item.to"
        custom
      >
        <a
          :href="href"
          :aria-label="item.label"
          :aria-current="isActive ? 'page' : undefined"
          class="group flex h-9 items-center gap-2.5 rounded-full px-3 text-sm transition-colors duration-150"
          :class="
            isActive
              ? 'bg-primary/10 font-medium text-primary'
              : 'text-muted hover:bg-elevated hover:text-highlighted'
          "
          @click="navigate"
        >
          <UIcon :name="item.icon" class="size-4 shrink-0" />
          <span class="truncate max-[520px]:hidden">{{ item.label }}</span>
        </a>
      </RouterLink>
    </nav>

    <div class="mt-auto flex items-center gap-2 border-t border-default pt-3 max-[820px]:mt-0 max-[820px]:ml-auto max-[820px]:border-t-0 max-[820px]:pt-0">
      <RouterLink v-slot="{ href, navigate, isActive }" :to="settingsItem.to" custom>
        <a
          :href="href"
          :aria-label="settingsItem.label"
          :title="settingsItem.label"
          :aria-current="isActive ? 'page' : undefined"
          class="grid size-9 shrink-0 place-items-center rounded-full transition-colors duration-150"
          :class="
            isActive
              ? 'bg-primary/10 text-primary'
              : 'text-muted hover:bg-elevated hover:text-highlighted'
          "
          @click="navigate"
        >
          <UIcon :name="settingsItem.icon" class="size-4 shrink-0" />
        </a>
      </RouterLink>
      <div class="ml-auto flex min-w-0 items-center gap-2">
        <span class="min-w-0 truncate text-xs text-muted max-[520px]:hidden">{{ masterLabel }}</span>
        <USwitch
          :model-value="enabled"
          :disabled="!snapshot || state.offline || busy"
          :loading="busy"
          color="primary"
          aria-label="启用或暂停全部映射"
          class="shrink-0"
          @update:model-value="onToggle"
        />
      </div>
    </div>
  </aside>
</template>
