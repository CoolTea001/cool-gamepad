<script setup lang="ts">
const navItems = [
  { to: '/input', label: '输入检测', icon: 'i-lucide-activity' },
  { to: '/mappings', label: '输入映射', icon: 'i-lucide-arrow-left-right' },
  { to: '/test', label: '模拟手柄', icon: 'i-lucide-flask-conical' },
]

const settingsItem = { to: '/settings', label: '设置', icon: 'i-lucide-settings' }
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
      <span class="grid size-8 shrink-0 place-items-center rounded-lg bg-primary text-inverted">
        <svg viewBox="0 0 48 48" class="size-5" aria-hidden="true">
          <path
            d="M15 14h18c5 0 9 3 10.5 8L47 30c1.6 5-2.4 9-7 7l-8-5c-1-0.6-2-0.8-3-0.8H19c-1 0-2 0.2-3 0.8l-8 5c-4.6 2-8.6-2-7-7l3.5-8C6 17 10 14 15 14Z"
            fill="currentColor"
          />
          <circle cx="17" cy="24" r="4.2" fill="var(--ui-bg)" />
          <circle cx="30" cy="24" r="4.2" fill="var(--ui-bg)" />
          <rect x="22" y="17" width="5" height="14" rx="2" fill="var(--ui-bg)" transform="rotate(90 24.5 24)" />
          <circle cx="33" cy="30" r="2.2" fill="var(--ui-bg)" />
          <circle cx="37" cy="26" r="2.2" fill="var(--ui-bg)" />
        </svg>
      </span>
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

    <div class="mt-auto border-t border-default pt-3 max-[820px]:mt-0 max-[820px]:ml-auto max-[820px]:border-t-0 max-[820px]:pt-0">
      <RouterLink v-slot="{ href, navigate, isActive }" :to="settingsItem.to" custom>
        <a
          :href="href"
          :aria-label="settingsItem.label"
          :title="settingsItem.label"
          :aria-current="isActive ? 'page' : undefined"
          class="group flex h-9 items-center gap-2.5 rounded-full px-3 text-sm transition-colors duration-150 max-[820px]:px-2.5"
          :class="
            isActive
              ? 'bg-primary/10 font-medium text-primary'
              : 'text-muted hover:bg-elevated hover:text-highlighted'
          "
          @click="navigate"
        >
          <UIcon :name="settingsItem.icon" class="size-4 shrink-0" />
          <span class="truncate max-[820px]:hidden">{{ settingsItem.label }}</span>
        </a>
      </RouterLink>
    </div>
  </aside>
</template>
