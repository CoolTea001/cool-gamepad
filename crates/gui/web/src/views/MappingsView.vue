<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue'
import { useToast } from '@nuxt/ui/composables'
import { useDaemon } from '@/composables/useDaemon'
import { useCaptureWizard } from '@/composables/useCaptureWizard'
import {
  PRESETS,
  errorText,
  platformName,
  sameSource,
  sameTarget,
  sourceText,
  styleName,
  targetText,
} from '@/lib/labels'
import type { Preset } from '@/lib/labels'
import type { BindingView } from '@/types/protocol'

const { state, command } = useDaemon()
const { startWizard } = useCaptureWizard()
const toast = useToast()

const snapshot = computed(() => state.snapshot)
const bindings = computed<BindingView[]>(() => snapshot.value?.bindings ?? [])
const connected = computed(() => Boolean(snapshot.value?.pad.connected))

const deviceName = computed(() => {
  if (!snapshot.value) return '—'
  return connected.value ? snapshot.value.device || '手柄' : '未连接手柄'
})
const deviceSub = computed(() => {
  const current = snapshot.value
  if (!current) return '正在连接 daemon…'
  if (!connected.value) return '连接手柄后即可开始映射'
  return `${current.poll_hz} Hz · ${styleName(current.style)} 手柄`
})
const daemonValue = computed(() => (snapshot.value ? `v${snapshot.value.daemon_version}` : '—'))
const daemonSub = computed(() => {
  const current = snapshot.value
  if (!current) return '在后台安静运行'
  return `${platformName(current.platform)} · 协议 ${current.protocol}`
})
const bindingSub = computed(() => {
  const current = snapshot.value
  if (!current) return '按键、鼠标与摇杆操作'
  if (!current.enabled) return '映射已暂停'
  if (!current.bindings.length) return '添加第一条映射'
  return `${current.bindings.length} 条映射在后台生效`
})

const activePresets = computed(() => {
  const active = new Set<string>()
  for (const preset of PRESETS) {
    if (bindings.value.some((binding) => sameSource(binding.source, preset.source) && sameTarget(binding.target, preset.target))) {
      active.add(preset.id)
    }
  }
  return active
})

const clearArmed = ref(false)
let clearTimer: number | undefined

function resetClear() {
  clearArmed.value = false
  if (clearTimer !== undefined) {
    window.clearTimeout(clearTimer)
    clearTimer = undefined
  }
}

async function onClearAll() {
  if (!snapshot.value?.bindings.length) return
  if (!clearArmed.value) {
    clearArmed.value = true
    if (clearTimer !== undefined) window.clearTimeout(clearTimer)
    clearTimer = window.setTimeout(() => {
      clearArmed.value = false
      clearTimer = undefined
    }, 3200)
    return
  }

  resetClear()
  try {
    await command({ op: 'clear_bindings' })
    toast.add({ title: '已清空全部映射', color: 'primary', icon: 'i-lucide-check' })
  } catch (error) {
    toast.add({ title: errorText(error), color: 'error', icon: 'i-lucide-triangle-alert' })
  }
}

async function togglePreset(preset: Preset) {
  if (!snapshot.value) return
  const existing = snapshot.value.bindings.find((binding) => sameSource(binding.source, preset.source))
  try {
    if (existing && sameTarget(existing.target, preset.target)) {
      await command({ op: 'remove_binding', source: existing.source })
    } else {
      await command({ op: 'set_binding', source: preset.source, target: preset.target })
    }
  } catch (error) {
    toast.add({ title: errorText(error), color: 'error', icon: 'i-lucide-triangle-alert' })
  }
}

async function removeBinding(binding: BindingView) {
  try {
    await command({ op: 'remove_binding', source: binding.source })
  } catch (error) {
    toast.add({ title: errorText(error), color: 'error', icon: 'i-lucide-triangle-alert' })
  }
}

onBeforeUnmount(resetClear)
</script>

<template>
  <div>
    <PageHeader
      kicker="MAPPINGS"
      title="输入映射"
      lede="把手柄按键、摇杆和扳机映射到键盘按键与鼠标操作。关闭窗口后，daemon 会继续在后台应用这些映射。"
    >
      <template #actions>
        <UButton
          color="neutral"
          :variant="clearArmed ? 'soft' : 'outline'"
          :label="clearArmed ? '再点一次以清空' : '清空全部'"
          :disabled="!bindings.length"
          @click="onClearAll"
        />
        <UButton color="primary" icon="i-lucide-plus" label="添加映射" @click="startWizard('binding')" />
      </template>
    </PageHeader>

    <div
      class="mb-4 grid grid-cols-3 divide-x divide-default overflow-hidden rounded-md border border-default bg-elevated/30 max-[620px]:grid-cols-1 max-[620px]:divide-x-0 max-[620px]:divide-y"
      role="group"
      aria-label="运行状态"
    >
      <div class="min-w-0 px-4 py-3.5">
        <p class="mb-1.5 font-mono text-[10px] tracking-[0.16em] text-dimmed uppercase">CONTROLLER</p>
        <div class="flex items-center gap-2 text-[15px] font-semibold text-highlighted">
          <span
            class="size-1.5 shrink-0 rounded-full"
            :class="connected ? 'bg-primary shadow-[0_0_8px_var(--ui-primary)]' : 'bg-[var(--ui-border-accented)]'"
            aria-hidden="true"
          />
          <span class="truncate">{{ deviceName }}</span>
        </div>
        <p class="mt-1 truncate text-[11px] text-muted">{{ deviceSub }}</p>
      </div>
      <div class="min-w-0 px-4 py-3.5">
        <p class="mb-1.5 font-mono text-[10px] tracking-[0.16em] text-dimmed uppercase">DAEMON</p>
        <div class="flex items-center gap-2 font-mono text-[15px] font-medium text-highlighted">
          <span
            class="size-1.5 shrink-0 rounded-full"
            :class="snapshot ? 'bg-primary shadow-[0_0_8px_var(--ui-primary)]' : 'bg-[var(--ui-border-accented)]'"
            aria-hidden="true"
          />
          <span class="truncate">{{ daemonValue }}</span>
        </div>
        <p class="mt-1 truncate text-[11px] text-muted">{{ daemonSub }}</p>
      </div>
      <div class="min-w-0 px-4 py-3.5">
        <p class="mb-1.5 font-mono text-[10px] tracking-[0.16em] text-dimmed uppercase">BINDINGS</p>
        <div class="flex items-baseline gap-1.5 font-mono text-[15px] font-medium text-highlighted">
          <span>{{ bindings.length }}</span>
          <span class="font-sans text-[11px] font-normal text-dimmed">条</span>
        </div>
        <p class="mt-1 truncate text-[11px] text-muted">{{ bindingSub }}</p>
      </div>
    </div>

    <section class="mb-4 rounded-md border border-default bg-elevated/30">
      <header class="flex items-start justify-between gap-3 px-4 pt-4 pb-3">
        <div>
          <h2 class="text-[15px] font-semibold text-highlighted">映射列表</h2>
          <p class="mt-0.5 text-[11.5px] text-dimmed">手柄输入 → 键鼠输出</p>
        </div>
        <UBadge color="neutral" variant="outline" size="sm" class="font-mono">{{ bindings.length }}</UBadge>
      </header>

      <div class="px-4 pb-4">
        <div v-if="!bindings.length" class="empty-state">
          <div class="mb-3.5 grid size-12 place-items-center rounded-lg border border-primary/20 bg-primary/10 text-primary">
            <UIcon name="i-lucide-gamepad-2" class="size-6" />
          </div>
          <h3 class="text-sm font-semibold text-highlighted">还没有映射</h3>
          <p class="mt-1.5 mb-4 max-w-[350px] text-xs leading-relaxed text-muted">
            按下一个手柄按键或组合，再选择要发送的键盘或鼠标操作，就能建立第一条映射。
          </p>
          <UButton color="primary" icon="i-lucide-plus" label="添加第一条映射" @click="startWizard('binding')" />
        </div>

        <div v-else class="flex flex-col gap-1.5">
          <div
            v-for="binding in bindings"
            :key="`${binding.index}-${binding.source_label}-${binding.target_label}`"
            data-mapping-row
            class="grid min-h-[42px] grid-cols-[8px_minmax(0,0.9fr)_20px_minmax(0,1.1fr)_40px_30px] items-center gap-2.5 rounded-md border px-2.5 py-2 transition-colors max-[620px]:grid-cols-[8px_minmax(0,1fr)_30px]"
            :class="
              binding.active
                ? 'border-primary/35 bg-primary/5'
                : 'border-default bg-default/25 hover:border-accented'
            "
          >
            <span
              class="size-1.5 rounded-full max-[620px]:col-start-1 max-[620px]:row-span-2"
              :class="binding.active ? 'bg-primary shadow-[0_0_8px_var(--ui-primary)]' : 'bg-[var(--ui-border-accented)]'"
              aria-hidden="true"
            />
            <span
              class="truncate text-[13px] font-medium text-highlighted max-[620px]:col-start-2 max-[620px]:row-start-1"
              :title="sourceText(binding.source_label)"
            >
              {{ sourceText(binding.source_label) }}
            </span>
            <span class="text-center font-mono text-xs text-dimmed max-[620px]:hidden" aria-hidden="true">→</span>
            <span
              class="truncate text-[12.5px] text-default max-[620px]:col-start-2 max-[620px]:row-start-2"
              :title="targetText(binding.target_label)"
            >
              {{ targetText(binding.target_label) }}
            </span>
            <span
              class="justify-self-end font-mono text-[9.5px] tracking-[0.08em] text-primary transition-opacity max-[620px]:hidden"
              :class="binding.active ? 'opacity-100' : 'opacity-0'"
              aria-hidden="true"
            >
              触发
            </span>
            <UButton
              color="neutral"
              variant="ghost"
              size="xs"
              square
              icon="i-lucide-x"
              class="justify-self-end max-[620px]:col-start-3 max-[620px]:row-span-2"
              :aria-label="`删除 ${sourceText(binding.source_label)} 的映射`"
              :title="`删除映射`"
              @click="removeBinding(binding)"
            />
          </div>
        </div>
      </div>
    </section>

    <section class="rounded-md border border-default bg-elevated/30 p-4">
      <header class="mb-3.5">
        <h2 class="text-[15px] font-semibold text-highlighted">快捷预设</h2>
        <p class="mt-0.5 text-[11.5px] text-dimmed">点一下即可添加常用映射</p>
      </header>

      <div class="grid gap-2 sm:grid-cols-3">
        <UButton
          v-for="preset in PRESETS"
          :key="preset.id"
          color="neutral"
          variant="outline"
          block
          class="h-auto justify-start gap-0 rounded-md p-3 text-left whitespace-normal"
          :class="activePresets.has(preset.id) ? 'border-primary/45 bg-primary/5' : ''"
          :aria-pressed="activePresets.has(preset.id)"
          @click="togglePreset(preset)"
        >
          <span class="flex w-full items-start gap-2.5">
            <span
              class="grid size-8 shrink-0 place-items-center rounded-md bg-elevated"
              :class="activePresets.has(preset.id) ? 'text-primary' : 'text-muted'"
            >
              <UIcon :name="preset.icon" class="size-4" />
            </span>
            <span class="min-w-0 flex-1">
              <span class="block text-[12.5px] font-medium text-highlighted">{{ preset.title }}</span>
              <span class="mt-0.5 block text-[11px] leading-snug text-muted">{{ preset.subtitle }}</span>
            </span>
            <UIcon
              :name="activePresets.has(preset.id) ? 'i-lucide-check' : 'i-lucide-plus'"
              class="mt-0.5 size-3.5 shrink-0"
              :class="activePresets.has(preset.id) ? 'text-primary' : 'text-dimmed'"
            />
          </span>
        </UButton>
      </div>
    </section>
  </div>
</template>

<style scoped>
.empty-state {
  display: flex;
  min-height: 220px;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 2rem 1.5rem;
  text-align: center;
  border: 1px dashed var(--ui-border);
  border-radius: calc(var(--ui-radius) * 2);
  background: color-mix(in oklab, var(--ui-bg) 70%, transparent);
}
</style>
