<script setup lang="ts">
import { computed, onMounted, watch } from 'vue'
import { useRoute } from 'vue-router'
import { useToast } from '@nuxt/ui/composables'
import { useApp } from '@/composables/useApp'
import { useSimShortcuts } from '@/composables/useSimShortcuts'

const route = useRoute()
const { state, initApp } = useApp()
// Keyboard shortcuts for the virtual controller live at app level: the pad is
// a device, so it must keep responding on the mapping page and in the wizard.
useSimShortcuts(() => route.name as string | undefined)
const toast = useToast()
const fullBleed = computed(() => Boolean(route.meta.fullBleed))

watch(
  () => route.meta.title,
  (title) => {
    document.title = title ? `${title} · Cool Gamepad` : 'Cool Gamepad'
  },
  { immediate: true }
)

// The two-second hold gesture reports its result through `flash`, so a toggle
// that happened while the window was closed still shows up on the next poll.
let seenFlash: boolean | null = null
watch(
  () => state.snapshot?.flash ?? null,
  (flash) => {
    if (flash === null) {
      seenFlash = null
      return
    }
    if (flash === seenFlash) return
    seenFlash = flash
    toast.add({
      title: flash ? '已通过按住手势开启映射' : '已通过按住手势暂停映射',
      color: flash ? 'primary' : 'neutral',
      icon: flash ? 'i-lucide-play' : 'i-lucide-pause',
    })
  }
)

onMounted(() => {
  void initApp()
})
</script>

<template>
  <UApp>
    <div class="grid min-h-dvh grid-cols-[232px_minmax(0,1fr)] max-[820px]:block">
      <AppSidebar />

      <div
        class="relative isolate flex min-w-0 flex-col"
        :class="
          fullBleed
            ? 'h-dvh overflow-hidden max-[820px]:h-auto max-[820px]:min-h-dvh max-[820px]:overflow-visible'
            : 'min-h-dvh'
        "
      >
        <div class="app-backdrop pointer-events-none absolute inset-0 -z-10" aria-hidden="true" />
        <AppTopbar v-if="!fullBleed" />

        <main
          :class="
            fullBleed
              ? 'relative flex min-h-0 flex-1 flex-col'
              : 'mx-auto w-full max-w-[1320px] flex-1 px-6 pt-5 pb-9 max-[760px]:px-4 max-[760px]:pt-4 max-[760px]:pb-7'
          "
        >
          <AppBanners />
          <RouterView v-slot="{ Component }">
            <Transition name="page" mode="out-in">
              <component :is="Component" :key="route.name" />
            </Transition>
          </RouterView>
        </main>

        <AppFooter v-if="!fullBleed" />
      </div>
    </div>

    <CaptureWizard />
    <OfflineOverlay />
  </UApp>
</template>
