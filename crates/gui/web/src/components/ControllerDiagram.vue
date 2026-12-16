<script setup lang="ts">
import { computed } from 'vue'
import { BIT, faceLabel } from '@/lib/labels'
import type { FaceStyle, Pad } from '@/types/protocol'

const props = defineProps<{
  pad: Pad
  style: FaceStyle
  connected: boolean
}>()

const lt = computed(() => Number(props.pad.lt) || 0)
const rt = computed(() => Number(props.pad.rt) || 0)
const ltOpacity = computed(() => (0.06 + (lt.value / 255) * 0.84).toFixed(3))
const rtOpacity = computed(() => (0.06 + (rt.value / 255) * 0.84).toFixed(3))
const ltOn = computed(() => props.connected && lt.value > 24)
const rtOn = computed(() => props.connected && rt.value > 24)

function active(bit: number): boolean {
  return props.connected && (props.pad.buttons & bit) !== 0
}

function faceGlyph(bit: number): string {
  return faceLabel(props.style, bit)
}

function knobTransform(x: number, y: number): string {
  const tx = ((Number(x) / 32767) * 18).toFixed(1)
  const ty = ((Number(y) / 32767) * 18).toFixed(1)
  return `translate(${tx} ${ty})`
}
</script>

<template>
  <div class="relative flex min-h-0 flex-1 items-center justify-center overflow-hidden">
    <svg
      class="controller-svg block size-full transition-[opacity,filter] duration-200 select-none"
      :class="connected ? '' : 'opacity-40 saturate-50'"
      viewBox="0 0 680 440"
      preserveAspectRatio="xMidYMid meet"
      role="img"
      aria-label="实时手柄状态"
    >
      <defs>
        <radialGradient id="padGlow" cx="50%" cy="45%" r="58%">
          <stop offset="0%" class="stop-glow-strong" />
          <stop offset="60%" class="stop-glow-mid" />
          <stop offset="100%" class="stop-glow-none" />
        </radialGradient>
        <linearGradient id="padBodyGrad" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" class="stop-body-top" />
          <stop offset="55%" class="stop-body-mid" />
          <stop offset="100%" class="stop-body-low" />
        </linearGradient>
      </defs>

      <ellipse cx="340" cy="235" rx="300" ry="190" fill="url(#padGlow)" />

      <g class="trigger" :class="{ 'is-on': ltOn }">
        <rect class="trigger-bg" x="160" y="6" width="108" height="68" rx="20" />
        <rect class="trigger-fill" x="160" y="6" width="108" height="68" rx="20" :style="{ opacity: ltOpacity }" />
        <text class="btn-label" x="214" y="44">LT</text>
      </g>
      <g class="trigger" :class="{ 'is-on': rtOn }">
        <rect class="trigger-bg" x="412" y="6" width="108" height="68" rx="20" />
        <rect class="trigger-fill" x="412" y="6" width="108" height="68" rx="20" :style="{ opacity: rtOpacity }" />
        <text class="btn-label" x="466" y="44">RT</text>
      </g>

      <path
        class="controller-body"
        d="M224 86 H456 C508 86 544 112 560 156 L614 318 C630 368 596 400 558 382 L466 334 C452 326 438 322 422 322 H258 C242 322 228 326 214 334 L122 382 C84 400 50 368 66 318 L120 156 C136 112 172 86 224 86 Z"
      />
      <path
        class="controller-rim"
        d="M226 96 H454 C501 96 534 119 549 160 L598 308 C611 347 587 372 561 360 L473 314 C456 304 438 300 418 300 H262 C242 300 224 304 207 314 L119 360 C93 372 69 347 82 308 L131 160 C146 119 179 96 226 96 Z"
      />

      <g class="pad-btn shoulder" :class="{ 'is-on': active(BIT.LB) }">
        <rect class="btn-shape" x="154" y="64" width="122" height="40" rx="18" />
        <text class="btn-label" x="215" y="89">LB</text>
      </g>
      <g class="pad-btn shoulder" :class="{ 'is-on': active(BIT.RB) }">
        <rect class="btn-shape" x="404" y="64" width="122" height="40" rx="18" />
        <text class="btn-label" x="465" y="89">RB</text>
      </g>

      <g class="pad-btn dpad" :class="{ 'is-on': active(BIT.UP) }">
        <rect class="btn-shape" x="209" y="142" width="32" height="46" rx="9" />
        <text class="dpad-glyph" x="225" y="160">▲</text>
      </g>
      <g class="pad-btn dpad" :class="{ 'is-on': active(BIT.DOWN) }">
        <rect class="btn-shape" x="209" y="174" width="32" height="46" rx="9" />
        <text class="dpad-glyph" x="225" y="210">▼</text>
      </g>
      <g class="pad-btn dpad" :class="{ 'is-on': active(BIT.LEFT) }">
        <rect class="btn-shape" x="177" y="172" width="46" height="32" rx="9" />
        <text class="dpad-glyph" x="196" y="193">◀</text>
      </g>
      <g class="pad-btn dpad" :class="{ 'is-on': active(BIT.RIGHT) }">
        <rect class="btn-shape" x="224" y="172" width="46" height="32" rx="9" />
        <text class="dpad-glyph" x="243" y="193">▶</text>
      </g>

      <g class="pad-btn face" :class="{ 'is-on': active(BIT.Y) }">
        <circle class="btn-shape" cx="455" cy="148" r="21" />
        <text class="btn-label" x="455" y="154">{{ faceGlyph(BIT.Y) }}</text>
      </g>
      <g class="pad-btn face" :class="{ 'is-on': active(BIT.B) }">
        <circle class="btn-shape" cx="491" cy="184" r="21" />
        <text class="btn-label" x="491" y="190">{{ faceGlyph(BIT.B) }}</text>
      </g>
      <g class="pad-btn face" :class="{ 'is-on': active(BIT.A) }">
        <circle class="btn-shape" cx="455" cy="220" r="21" />
        <text class="btn-label" x="455" y="226">{{ faceGlyph(BIT.A) }}</text>
      </g>
      <g class="pad-btn face" :class="{ 'is-on': active(BIT.X) }">
        <circle class="btn-shape" cx="419" cy="184" r="21" />
        <text class="btn-label" x="419" y="190">{{ faceGlyph(BIT.X) }}</text>
      </g>

      <g transform="translate(272 268)">
        <circle class="stick-base" r="40" />
        <g class="stick-knob" :transform="knobTransform(pad.lx, pad.ly)">
          <circle class="stick-knob-body" r="24" />
          <circle class="stick-knob-dimple" r="8" />
        </g>
      </g>
      <g transform="translate(408 268)">
        <circle class="stick-base" r="40" />
        <g class="stick-knob" :transform="knobTransform(pad.rx, pad.ry)">
          <circle class="stick-knob-body" r="24" />
          <circle class="stick-knob-dimple" r="8" />
        </g>
      </g>

      <g class="pad-btn pill-btn" :class="{ 'is-on': active(BIT.BACK) }">
        <rect class="btn-shape" x="299" y="196" width="28" height="16" rx="8" />
        <title>返回</title>
      </g>
      <g class="pad-btn pill-btn" :class="{ 'is-on': active(BIT.START) }">
        <rect class="btn-shape" x="353" y="196" width="28" height="16" rx="8" />
        <title>开始</title>
      </g>
      <circle class="guide-btn" cx="340" cy="138" r="9" />
    </svg>

    <div v-if="!connected" class="pointer-events-none absolute inset-0 grid place-items-center text-sm text-muted">
      未连接手柄
    </div>
  </div>
</template>

<style scoped>
.controller-svg {
  user-select: none;
  pointer-events: none;
}

.stop-glow-strong {
  stop-color: var(--ui-primary);
  stop-opacity: 0.14;
}

.stop-glow-mid {
  stop-color: var(--ui-primary);
  stop-opacity: 0.04;
}

.stop-glow-none {
  stop-color: var(--ui-primary);
  stop-opacity: 0;
}

.stop-body-top {
  stop-color: color-mix(in oklab, var(--ui-bg-elevated) 84%, var(--ui-text) 12%);
}

.stop-body-mid {
  stop-color: color-mix(in oklab, var(--ui-bg-elevated) 80%, var(--ui-bg) 20%);
}

.stop-body-low {
  stop-color: color-mix(in oklab, var(--ui-bg) 92%, var(--ui-text) 4%);
}

.controller-body {
  fill: url(#padBodyGrad);
  stroke: var(--ui-border-accented);
  stroke-width: 1.5;
}

.controller-rim {
  fill: none;
  stroke: var(--ui-border-accented);
  stroke-width: 1.2;
  opacity: 0.55;
}

.btn-shape {
  fill: color-mix(in oklab, var(--ui-bg-elevated) 78%, var(--ui-text) 12%);
  stroke: var(--ui-border-accented);
  stroke-width: 1.2;
  transition: fill 0.08s ease, stroke 0.08s ease, filter 0.08s ease;
}

.face .btn-shape {
  fill: color-mix(in oklab, var(--ui-bg-elevated) 74%, var(--ui-text) 16%);
}

.shoulder .btn-shape,
.pill-btn .btn-shape {
  fill: color-mix(in oklab, var(--ui-bg-elevated) 82%, var(--ui-bg) 18%);
}

.btn-label {
  fill: var(--ui-text);
  font-family: var(--font-sans);
  font-size: 14px;
  font-weight: 700;
  text-anchor: middle;
  dominant-baseline: middle;
  letter-spacing: 0;
  pointer-events: none;
}

.face .btn-label {
  font-size: 17px;
}

.shoulder .btn-label {
  font-size: 11px;
  letter-spacing: 0.03em;
}

.trigger .btn-label {
  font-size: 12px;
  letter-spacing: 0.04em;
}

.dpad-glyph {
  fill: color-mix(in oklab, var(--ui-text) 55%, transparent);
  font-family: var(--font-sans);
  font-size: 9px;
  text-anchor: middle;
  pointer-events: none;
}

.pad-btn.is-on .btn-shape {
  fill: var(--ui-primary);
  stroke: var(--ui-primary);
  filter: drop-shadow(0 0 7px color-mix(in oklab, var(--ui-primary) 58%, transparent));
}

.pad-btn.is-on .btn-label,
.pad-btn.is-on .dpad-glyph {
  fill: var(--ui-bg);
}

.trigger-bg {
  fill: color-mix(in oklab, var(--ui-bg-elevated) 84%, var(--ui-bg) 16%);
  stroke: var(--ui-border);
  stroke-width: 1.2;
  transition: stroke 0.08s ease;
}

.trigger-fill {
  fill: var(--ui-primary);
  transition: opacity 0.08s ease;
  pointer-events: none;
}

.trigger.is-on .trigger-bg {
  stroke: color-mix(in oklab, var(--ui-primary) 55%, transparent);
}

.trigger.is-on .btn-label {
  fill: var(--ui-text-highlighted);
}

.stick-base {
  fill: var(--ui-bg);
  stroke: var(--ui-border);
  stroke-width: 1.2;
}

.stick-knob-body {
  fill: color-mix(in oklab, var(--ui-bg-elevated) 76%, var(--ui-text) 16%);
  stroke: var(--ui-border-accented);
  stroke-width: 1.2;
}

.stick-knob-dimple {
  fill: var(--ui-bg);
}

.guide-btn {
  fill: color-mix(in oklab, var(--ui-bg-elevated) 82%, var(--ui-bg) 18%);
  stroke: var(--ui-border);
  stroke-width: 1.2;
}
</style>
