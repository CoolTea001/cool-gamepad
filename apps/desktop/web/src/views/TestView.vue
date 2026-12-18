<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useToast } from '@nuxt/ui/composables'
import { useApp } from '@/composables/useApp'
import { useVirtualPad } from '@/composables/useVirtualPad'
import { BIT, faceLabel, formatTime, sourceText, styleName, targetText } from '@/lib/labels'
import type { FaceStyle, Pad, SimKind } from '@/types/protocol'

const { state, setFastPoll } = useApp()
const pad = useVirtualPad()
const toast = useToast()

const KINDS: { value: SimKind; label: string; hint: string }[] = [
  { value: 'xbox', label: 'Xbox', hint: '面键印 A / B / X / Y' },
  { value: 'switch', label: 'Switch', hint: '面键印 B / A / Y / X（位置相同）' },
  { value: 'playstation', label: 'PlayStation', hint: '面键印 × / ○ / □ / △' },
]

const STYLE_FOR: Record<SimKind, FaceStyle> = {
  xbox: 'xbox',
  switch: 'nintendo',
  playstation: 'playstation',
}

const chosen = ref<SimKind>('xbox')

const snapshot = computed(() => state.snapshot)
const sim = computed(() => snapshot.value?.sim ?? null)
const connected = computed(() => Boolean(sim.value?.active))
const padState = computed<Pad>(() => snapshot.value?.pad ?? {
  connected: false,
  buttons: 0,
  lt: 0,
  rt: 0,
  lx: 0,
  ly: 0,
  rx: 0,
  ry: 0,
})
const style = computed<FaceStyle>(() => (connected.value ? STYLE_FOR[sim.value?.kind ?? 'xbox'] : 'xbox'))
const outputs = computed(() => sim.value?.outputs ?? [])
const hit = computed(() => new Set(sim.value?.hit ?? []))
const bindings = computed(() => snapshot.value?.bindings ?? [])

async function pick(next: SimKind) {
  chosen.value = next
  // Switching family while connected is rejected by the backend; disconnect
  // first, then come back as the requested pad.
  if (connected.value) {
    if (sim.value?.kind === next) return
    await pad.disconnect()
  }
  await pad.connect(next)
}

async function toggle() {
  if (connected.value) await pad.disconnect()
  else await pad.connect(chosen.value)
}

onMounted(() => setFastPoll('test', true))

onBeforeUnmount(() => {
  setFastPoll('test', false)
  // The pad itself stays connected: it is a device, not a page. Closing the
  // window disconnects it (the Rust side does that on window destroy).
})

function faceName(bit: number): string {
  return faceLabel(style.value, bit)
}

function copyTrace() {
  const lines = outputs.value
    .slice()
    .reverse()
    .map((row) => `${formatTime(row.at_ms)}  ${row.label}`)
    .join('\n')
  if (!lines) return
  void navigator.clipboard?.writeText(lines).then(
    () => toast.add({ title: '已复制输出记录', color: 'primary', icon: 'i-lucide-clipboard-check' }),
    () => toast.add({ title: '复制失败', color: 'error', icon: 'i-lucide-triangle-alert' })
  )
}
</script>

<template>
  <div>
    <PageHeader
      kicker="TEST BENCH"
      title="模拟手柄"
      lede="用鼠标或键盘按下一只虚拟手柄，Cool Gamepad 会像收到真实手柄输入一样响应：映射会触发，捕获向导能录到组合键，事件日志也会出现按键。输出只记录、不注入系统。"
    >
      <template #actions>
        <UButton
          v-if="connected"
          color="neutral"
          variant="outline"
          icon="i-lucide-unplug"
          label="断开"
          @click="toggle"
        />
        <UButton
          v-else
          color="primary"
          icon="i-lucide-plug"
          label="连接模拟手柄"
          :loading="pad.busy.value"
          @click="toggle"
        />
      </template>
    </PageHeader>

    <!--
      The breakpoint is measured against the content column, not the window:
      the sidebar takes 232 px, so the default 1060 px window leaves ~800 px.
      At 720 px the pad still gets ~420 px, which is enough to click precisely,
      and the readout column sits beside it instead of below the fold.
    -->
    <div class="grid gap-4 min-[720px]:grid-cols-[minmax(0,1fr)_280px]">
      <section class="flex min-h-[340px] flex-col rounded-md border border-default bg-elevated/30">
        <header class="flex flex-wrap items-center justify-between gap-3 border-b border-default px-4 py-3">
          <div class="flex items-center gap-2">
            <span
              class="size-1.5 rounded-full"
              :class="connected ? 'bg-primary shadow-[0_0_8px_var(--ui-primary)]' : 'bg-[var(--ui-border-accented)]'"
              aria-hidden="true"
            />
            <span class="text-[13px] font-medium text-highlighted">
              {{ connected ? `${styleName(style)} 模拟手柄` : '未连接模拟手柄' }}
            </span>
          </div>

          <div class="flex flex-wrap items-center gap-1.5" role="group" aria-label="手柄类型">
            <UButton
              v-for="option in KINDS"
              :key="option.value"
              size="xs"
              :color="chosen === option.value ? 'primary' : 'neutral'"
              :variant="chosen === option.value ? 'soft' : 'outline'"
              :label="option.label"
              :title="option.hint"
              @click="pick(option.value)"
            />
          </div>
        </header>

        <button
          v-if="!connected"
          type="button"
          class="group flex flex-1 flex-col items-center justify-center gap-3 px-6 py-10 text-center"
          @click="toggle"
        >
          <span class="grid size-14 place-items-center rounded-xl border border-primary/25 bg-primary/10 text-primary transition-colors group-hover:bg-primary/15">
            <UIcon name="i-lucide-gamepad-2" class="size-7" />
          </span>
          <span class="text-sm font-semibold text-highlighted">连接一只虚拟手柄</span>
          <span class="max-w-[42ch] text-[12px] leading-relaxed text-muted">
            连接后可以用鼠标点击手柄，也可以用键盘：J / K / L / ; 是四个面键，Q / E 是肩键，方向键是十字键，W / S 是扳机。
          </span>
        </button>

        <div v-else class="relative flex min-h-0 flex-1 flex-col">
          <ControllerDiagram
            :pad="padState"
            :style="style"
            :connected="connected"
            :device="snapshot?.device ?? null"
            interactive
            @button="pad.button"
            @trigger="pad.trigger"
            @stick="pad.stick"
          />
          <p class="pointer-events-none mx-auto mb-2.5 w-fit max-w-[calc(100%-1rem)] rounded-full border border-default bg-default/80 px-3 py-1 text-center font-mono text-[9.5px] tracking-[0.12em] text-dimmed uppercase">
            点击 / 拖动 · 键盘 J K L ; Q E · 方向键 · W S（换页后仍生效）· C 连接/断开
          </p>
        </div>
      </section>

      <div class="flex flex-col gap-4">
        <section class="rounded-md border border-default bg-elevated/30 p-4">
          <header class="mb-3 flex items-center justify-between gap-2">
            <div>
              <h2 class="text-[13.5px] font-semibold text-highlighted">引擎输出</h2>
              <p class="mt-0.5 text-[11px] text-dimmed">本该注入的键鼠事件（仅记录）</p>
            </div>
            <UButton
              color="neutral"
              variant="ghost"
              size="xs"
              square
              icon="i-lucide-clipboard"
              :disabled="!outputs.length"
              aria-label="复制输出记录"
              @click="copyTrace"
            />
          </header>

          <p v-if="!outputs.length" class="rounded-md border border-dashed border-default px-3 py-6 text-center text-[11.5px] leading-relaxed text-dimmed">
            按下按键后，这里会列出映射产出的键盘或鼠标事件。
          </p>
          <div v-else class="flex max-h-[220px] flex-col gap-0.5 overflow-y-auto pr-1">
            <p
              v-for="(row, index) in outputs"
              :key="`${row.at_ms}-${index}`"
              class="flex items-baseline justify-between gap-3 rounded px-1.5 py-1 font-mono text-[11px] odd:bg-elevated/40"
            >
              <span class="truncate text-default">{{ row.label }}</span>
              <span class="shrink-0 text-[9.5px] tabular-nums text-dimmed">{{ formatTime(row.at_ms) }}</span>
            </p>
          </div>
        </section>

        <section class="rounded-md border border-default bg-elevated/30 p-4">
          <header class="mb-3">
            <h2 class="text-[13.5px] font-semibold text-highlighted">命中的映射</h2>
            <p class="mt-0.5 text-[11px] text-dimmed">当前被虚拟手柄满足的输入</p>
          </header>

          <p v-if="!bindings.length" class="rounded-md border border-dashed border-default px-3 py-5 text-center text-[11.5px] leading-relaxed text-dimmed">
            还没有映射。<RouterLink to="/mappings" class="text-primary underline-offset-2 hover:underline">去添加一条</RouterLink>，再回来按对应的按键。
          </p>
          <div v-else class="flex flex-col gap-1">
            <div
              v-for="binding in bindings"
              :key="binding.index"
              class="flex min-w-0 items-center gap-2 rounded border px-2 py-1.5 text-[11.5px] transition-colors"
              :class="hit.has(binding.index) ? 'border-primary/40 bg-primary/5' : 'border-default/60 bg-default/20'"
            >
              <span
                class="size-1.5 shrink-0 rounded-full"
                :class="hit.has(binding.index) ? 'bg-primary shadow-[0_0_6px_var(--ui-primary)]' : 'bg-[var(--ui-border-accented)]'"
                aria-hidden="true"
              />
              <span class="min-w-0 truncate font-medium text-highlighted">{{ sourceText(binding.source_label) }}</span>
              <span class="shrink-0 font-mono text-[10px] text-dimmed">→</span>
              <span class="min-w-0 truncate text-default">{{ targetText(binding.target_label) }}</span>
            </div>
          </div>
        </section>

        <section class="rounded-md border border-default bg-elevated/30 p-4">
          <header class="mb-2.5">
            <h2 class="text-[13.5px] font-semibold text-highlighted">当前读数</h2>
          </header>
          <dl class="grid grid-cols-2 gap-x-3 gap-y-1.5 font-mono text-[10.5px]">
            <dt class="text-dimmed">buttons</dt>
            <dd class="text-right tabular-nums text-default">0x{{ padState.buttons.toString(16).toUpperCase().padStart(4, '0') }}</dd>
            <dt class="text-dimmed">lt / rt</dt>
            <dd class="text-right tabular-nums text-default">{{ padState.lt }} / {{ padState.rt }}</dd>
            <dt class="text-dimmed">left</dt>
            <dd class="text-right tabular-nums text-default">{{ padState.lx }}, {{ padState.ly }}</dd>
            <dt class="text-dimmed">right</dt>
            <dd class="text-right tabular-nums text-default">{{ padState.rx }}, {{ padState.ry }}</dd>
            <dt class="text-dimmed">设备</dt>
            <dd class="truncate text-right text-default" :title="snapshot?.device ?? '—'">
              {{ connected ? faceName(BIT.A) + ' 面键' : '—' }}
            </dd>
          </dl>
        </section>
      </div>
    </div>
  </div>
</template>
