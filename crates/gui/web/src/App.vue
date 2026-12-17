<script setup lang="ts">
import { computed, onMounted, watch } from 'vue'
import { useRoute } from 'vue-router'
import { useToast } from '@nuxt/ui/composables'
import { useDaemon } from '@/composables/useDaemon'

const route = useRoute()
const { state, initDaemon } = useDaemon()
const toast = useToast()
const fullBleed = computed(() => Boolean(route.meta.fullBleed))

watch(
  () => route.meta.title,
  (title) => {
    document.title = title ? `${title} · Cool Gamepad` : 'Cool Gamepad'
  },
  { immediate: true }
)

// The daemon's two-second hold gesture reports its result through `flash`.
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
  void initDaemon()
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
        <AppTopbar />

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
