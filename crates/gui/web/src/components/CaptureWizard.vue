<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch, watchEffect } from 'vue'
import { useToast } from '@nuxt/ui/composables'
import { useCaptureWizard } from '@/composables/useCaptureWizard'
import { useDaemon } from '@/composables/useDaemon'
import { QUICK_TARGETS, buttonsLabel, keyLabel, sourceText } from '@/lib/labels'
import type { Target } from '@/types/protocol'

const { state: daemon } = useDaemon()
const { wizard, cancelWizard, chooseAnalog, finishBinding, handleSnapshot } = useCaptureWizard()
const toast = useToast()

const captureZone = ref<HTMLElement | null>(null)
const manualKey = ref('')

const snapshot = computed(() => daemon.snapshot)
const connected = computed(() => Boolean(snapshot.value?.pad.connected))
const isBinding = computed(() => wizard.kind === 'binding')
const editable = computed(() => wizard.held.length === 0 && !wizard.finishing)

const modalOpen = computed({
  get: () => wizard.open,
  set: (value: boolean) => {
    if (!value) void cancelWizard()
  },
})

const modalTitle = computed(() => {
  if (wizard.kind === 'toggle') return '按住切换手势'
  return wizard.step === 'source' ? '按下一个手柄输入' : '选择输出'
})

const modalDescription = computed(() => {
  if (wizard.kind === 'toggle') return '按住手柄组合 2 秒即可切换映射。'
  if (wizard.step === 'source') return '按住多个按键可组成组合，全部松开后进入下一步。'
  return `来自 ${sourceText(wizard.sourceLabel)} 的输入将发送到所选按键或鼠标操作。`
})

const liveKicker = computed(() => {
  if (wizard.kind === 'toggle') return '按住 2 秒'
  if (wizard.step === 'source') return '手柄输入'
  return `输出 · 来自 ${sourceText(wizard.sourceLabel)}`
})

const live = computed(() => {
  const current = snapshot.value
  const isInputStep = wizard.kind === 'toggle' || wizard.step === 'source'

  if (isInputStep) {
    const mask = connected.value && current ? current.pad.buttons : 0
    const text = !current
      ? '正在等待 daemon…'
      : mask
        ? buttonsLabel(mask, current.style)
        : connected.value
          ? '等待手柄输入…'
          : '未连接手柄'
    let hint = wizard.kind === 'toggle' ? '松开所有按键以确认手势。' : '松开所有按键以确认输入。'
    let warning = false

    if (!current) {
      hint = '正在等待 daemon…'
    } else if (!connected.value) {
      hint = '连接手柄后即可继续。'
    } else if (!current.capture.active) {
      hint = '捕获已停止，请取消后重试。'
      warning = true
    }

    return { text, waiting: !mask, hint, warning }
  }

  const labels = wizard.held.map((code) => keyLabel(code, daemon.keyMap))
  const text = labels.length ? labels.join(' + ') : '请按下按键…'
  let hint = '松开全部按键以保存。'
  let warning = false

  if (!current) {
    hint = '正在等待 daemon…'
  } else if (wizard.finishing) {
    hint = '正在保存…'
  } else if (!current.capture.active) {
    hint = '捕获已停止，请取消后重试。'
    warning = true
  }
  return { text, waiting: labels.length === 0, hint, warning }
})

const footerHint = computed(() => {
  if (wizard.kind === 'toggle') return '映射暂停时同样有效。请选择正常游戏中不会按到的组合。'
  if (wizard.step === 'source') return '摇杆和扳机适合搭配鼠标移动、滚轮向上 / 向下。'
  return 'Esc 也可以作为输出按键。要放弃请点“取消”。'
})

function focusCapture() {
  nextTick(() => {
    captureZone.value?.focus({ preventScroll: true })
  })
}

// Snapshot watcher drives the two-step capture wizard and the 2s gesture capture.
watch(snapshot, (next) => {
  if (next && wizard.open) handleSnapshot(next)
})

watch(
  () => [wizard.open, wizard.step] as const,
  ([open, step]) => {
    if (open && wizard.kind === 'binding' && step === 'target') focusCapture()
  }
)

watchEffect(() => {
  if (!wizard.open || wizard.step !== 'target') return
  if (!manualKey.value || !daemon.keys.some((key) => key.code === manualKey.value)) {
    manualKey.value = daemon.keys[0]?.code ?? ''
  }
})

function isTextEntry(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false
  const tag = target.tagName
  return tag === 'INPUT' || tag === 'SELECT' || tag === 'TEXTAREA' || target.isContentEditable
}

function onKeyDown(event: KeyboardEvent) {
  if (!wizard.open || wizard.kind !== 'binding' || wizard.step !== 'target' || wizard.finishing) return
  if (isTextEntry(event.target)) return
  if (event.code === 'Unidentified') return

  event.preventDefault()
  event.stopPropagation()
  if (event.repeat) return

  if (!daemon.keyMap.has(event.code)) {
    toast.add({
      title: `暂不支持按键“${event.code}”。`,
      color: 'error',
      icon: 'i-lucide-triangle-alert',
    })
    return
  }

  if (!wizard.held.includes(event.code)) {
    wizard.held.push(event.code)
    if (!wizard.keys.includes(event.code) && wizard.keys.length < 8) {
      wizard.keys.push(event.code)
    }
  }
}

function onKeyUp(event: KeyboardEvent) {
  if (!wizard.open || wizard.kind !== 'binding' || wizard.step !== 'target') return
  if (isTextEntry(event.target)) return
  if (!wizard.held.includes(event.code)) return

  event.preventDefault()
  event.stopPropagation()
  wizard.held = wizard.held.filter((code) => code !== event.code)

  if (wizard.held.length === 0 && wizard.keys.length > 0 && !wizard.finishing) {
    void finishBinding({ type: 'keys', keys: wizard.keys.slice() })
  }
}

function onWindowBlur() {
  if (wizard.open && wizard.kind === 'binding' && wizard.step === 'target' && wizard.held.length) {
    wizard.held = []
  }
}

function removeKey(code: string) {
  wizard.keys = wizard.keys.filter((key) => key !== code)
}

function addManualKey() {
  const code = manualKey.value
  if (!code) return
  if (wizard.keys.length >= 8) {
    toast.add({ title: '一条映射最多发送 8 个按键。', color: 'error', icon: 'i-lucide-triangle-alert' })
    return
  }
  if (!wizard.keys.includes(code)) wizard.keys.push(code)
}

function saveManualKeys() {
  const keys = wizard.keys.slice()
  if (!keys.length) {
    toast.add({ title: '请至少选择一个按键。', color: 'error', icon: 'i-lucide-triangle-alert' })
    return
  }
  void finishBinding({ type: 'keys', keys })
}

function pickTarget(target: Target) {
  void finishBinding(target)
}

onMounted(() => {
  window.addEventListener('keydown', onKeyDown, true)
  window.addEventListener('keyup', onKeyUp, true)
  window.addEventListener('blur', onWindowBlur)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeyDown, true)
  window.removeEventListener('keyup', onKeyUp, true)
  window.removeEventListener('blur', onWindowBlur)
})
</script>

<template>
  <UModal
    v-model:open="modalOpen"
    :title="modalTitle"
    :description="modalDescription"
    :dismissible="!wizard.finishing"
    :close="!wizard.finishing"
    :ui="{ content: 'sm:max-w-[620px]' }"
  >
    <template #body>
      <div
        v-if="isBinding"
        class="mb-4 flex items-center gap-2 font-mono text-[10.5px] tracking-[0.08em]"
        aria-hidden="true"
      >
        <span
          class="inline-flex items-center gap-1.5"
          :class="wizard.step === 'source' ? 'text-highlighted' : 'text-dimmed'"
        >
          <span
            class="size-1.5 rounded-full"
            :class="wizard.step === 'source' ? 'bg-primary shadow-[0_0_8px_var(--ui-primary)]' : 'bg-primary'"
          />
          手柄输入
        </span>
        <span class="h-px w-8 bg-[var(--ui-border)]" />
        <span
          class="inline-flex items-center gap-1.5"
          :class="wizard.step === 'target' ? 'text-highlighted' : 'text-dimmed'"
        >
          <span
            class="size-1.5 rounded-full"
            :class="wizard.step === 'target' ? 'bg-primary shadow-[0_0_8px_var(--ui-primary)]' : 'bg-[var(--ui-border-accented)]'"
          />
          键鼠输出
        </span>
      </div>

      <div
        ref="captureZone"
        tabindex="-1"
        class="capture-zone flex min-h-[157px] flex-col items-center justify-center rounded-md border px-5 py-5 text-center outline-none"
        :class="live.waiting ? 'border-default bg-default/30' : 'capture-live border-primary/50 bg-primary/5'"
      >
        <p class="mb-2 font-mono text-[10px] tracking-[0.16em] text-dimmed uppercase">{{ liveKicker }}</p>
        <p
          class="min-h-10 leading-tight font-semibold tracking-tight break-words"
          :class="live.waiting ? 'text-[1.05rem] font-medium text-dimmed' : 'text-[clamp(1.35rem,3vw,1.9rem)] text-primary'"
        >
          {{ live.text }}
        </p>
        <p class="mt-1.5 text-[11px] leading-snug" :class="live.warning ? 'text-warning' : 'text-muted'">
          {{ live.hint }}
        </p>
      </div>

      <template v-if="wizard.kind === 'binding' && wizard.step === 'source'">
        <div class="mt-4">
          <p class="mb-2.5 font-mono text-[10px] tracking-[0.12em] text-dimmed uppercase">或选择摇杆 / 扳机</p>
          <div class="flex flex-wrap gap-1.5">
            <UButton color="neutral" variant="outline" size="sm" label="右摇杆" @click="chooseAnalog('right_stick')" />
            <UButton color="neutral" variant="outline" size="sm" label="LT" @click="chooseAnalog('lt')" />
            <UButton color="neutral" variant="outline" size="sm" label="RT" @click="chooseAnalog('rt')" />
          </div>
        </div>
      </template>

      <template v-else-if="wizard.step === 'target'">
        <div class="mt-3 flex min-h-[31px] flex-wrap gap-1.5">
          <span v-if="!wizard.keys.length" class="pt-1 text-[11px] text-dimmed">
            还没有按键，请按下按键或使用手动选键。
          </span>
          <span
            v-for="code in wizard.keys"
            :key="code"
            class="inline-flex h-7 items-center gap-1 rounded-md border border-primary/30 bg-primary/10 px-2 text-[11px] font-medium text-primary"
          >
            {{ keyLabel(code, daemon.keyMap) }}
            <button
              v-if="editable"
              type="button"
              class="grid size-4 place-items-center rounded-full bg-elevated text-[11px] leading-none text-muted hover:bg-error/20 hover:text-error"
              :aria-label="`移除 ${keyLabel(code, daemon.keyMap)}`"
              @click="removeKey(code)"
            >
              ×
            </button>
          </span>
        </div>

        <div class="mt-4">
          <p class="mb-2.5 font-mono text-[10px] tracking-[0.12em] text-dimmed uppercase">或直接选择输出</p>
          <div class="flex flex-wrap gap-1.5">
            <UButton
              v-for="item in QUICK_TARGETS"
              :key="item.label"
              color="neutral"
              variant="outline"
              size="sm"
              :label="item.label"
              :disabled="Boolean(item.needsRightStick && wizard.source?.type !== 'right_stick') || wizard.finishing"
              @click="pickTarget(item.target)"
            />
          </div>
        </div>

        <details class="mt-4 border-t border-default pt-3">
          <summary class="cursor-pointer text-[11.5px] text-muted hover:text-highlighted">手动选键</summary>
          <div class="mt-2.5 flex flex-wrap items-center gap-2">
            <select
              v-model="manualKey"
              aria-label="手动选择按键"
              class="h-8 min-w-[170px] rounded-md border border-default bg-default px-2 text-[11.5px] text-default"
            >
              <option v-for="key in daemon.keys" :key="key.code" :value="key.code">{{ key.label }}</option>
            </select>
            <UButton color="neutral" variant="outline" size="xs" label="添加按键" @click="addManualKey" />
            <UButton color="primary" size="xs" label="使用这些按键" @click="saveManualKeys" />
            <p class="basis-full text-[10.5px] leading-relaxed text-dimmed">
              捕获区域获得焦点时会自动捕获按键。若某个系统快捷键被拦截，可在这里手动添加。
            </p>
          </div>
        </details>
      </template>
    </template>

    <template #footer>
      <div class="flex w-full items-center justify-between gap-3">
        <span class="text-[10.5px] leading-snug text-dimmed">{{ footerHint }}</span>
        <UButton
          color="neutral"
          variant="ghost"
          label="取消"
          :disabled="wizard.finishing"
          @click="cancelWizard"
        />
      </div>
    </template>
  </UModal>
</template>

<style scoped>
.capture-zone {
  transition: border-color 0.15s ease, box-shadow 0.15s ease, background-color 0.15s ease;
}

.capture-live {
  box-shadow:
    0 0 0 3px color-mix(in oklab, var(--ui-primary) 8%, transparent),
    0 12px 45px color-mix(in oklab, var(--ui-primary) 8%, transparent);
}
</style>
