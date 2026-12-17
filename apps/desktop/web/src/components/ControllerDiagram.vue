<script setup lang="ts">
import { computed } from 'vue'
import { BIT, faceLabel } from '@/lib/labels'
import type { FaceStyle, Pad } from '@/types/protocol'

const props = defineProps<{
  pad: Pad
  style: FaceStyle
  connected: boolean
  /** When true every button, trigger and stick is a click target. */
  interactive?: boolean
}>()

const emit = defineEmits<{
  button: [bit: number, down: boolean]
  trigger: [which: 'lt' | 'rt', value: number]
  stick: [which: 'left' | 'right', x: number, y: number]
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

// ---- interaction (test page) -------------------------------------------
// Pointer capture keeps a press alive while the pointer leaves the button, so
// dragging from one face button to another does not leave the first one stuck.

function press(bit: number, event: PointerEvent) {
  if (!props.interactive) return
  ;(event.currentTarget as Element | null)?.setPointerCapture?.(event.pointerId)
  emit('button', bit, true)
}

function release(bit: number) {
  if (!props.interactive) return
  emit('button', bit, false)
}

function onKey(bit: number, event: KeyboardEvent) {
  if (!props.interactive) return
  if (event.key !== 'Enter' && event.key !== ' ') return
  event.preventDefault()
  emit('button', bit, true)
}

function onKeyUp(bit: number, event: KeyboardEvent) {
  if (!props.interactive) return
  if (event.key !== 'Enter' && event.key !== ' ') return
  emit('button', bit, false)
}

/** Trigger buttons are clicks; a long press ramps the analog value in TS. */
const rampTimers = new Map<'lt' | 'rt', number>()

function stopRamp(which: 'lt' | 'rt') {
  const timer = rampTimers.get(which)
  if (timer !== undefined) {
    window.clearInterval(timer)
    rampTimers.delete(which)
  }
}

/**
 * A trigger press ramps 0 -> 255 over `TRIGGER_PULL_MS`, the way squeezing a
 * real analog trigger does. Wheel speed is level-dependent in the engine, so a
 * ramp is visible in the output trace; a release drops straight to 0.
 */
const TRIGGER_PULL_MS = 420

function pullTrigger(which: 'lt' | 'rt', event: PointerEvent | KeyboardEvent) {
  if (!props.interactive) return
  if (event instanceof PointerEvent) {
    ;(event.currentTarget as Element | null)?.setPointerCapture?.(event.pointerId)
  }
  stopRamp(which)
  const startedAt = performance.now()
  emit('trigger', which, 0)
  const timer = window.setInterval(() => {
    const held = performance.now() - startedAt
    if (held >= TRIGGER_PULL_MS) {
      stopRamp(which)
      emit('trigger', which, 255)
      return
    }
    emit('trigger', which, Math.round((held / TRIGGER_PULL_MS) * 255))
  }, 40)
  rampTimers.set(which, timer)
}

function releaseTrigger(which: 'lt' | 'rt') {
  if (!props.interactive) return
  stopRamp(which)
  emit('trigger', which, 0)
}

// ---- analog sticks ------------------------------------------------------

const STICK_RADIUS = 34

function moveStick(which: 'left' | 'right', cx: number, cy: number, event: PointerEvent) {
  if (!props.interactive) return
  const svg = (event.currentTarget as SVGElement | null)?.ownerSVGElement
  if (!svg) return
  const point = svg.createSVGPoint()
  point.x = event.clientX
  point.y = event.clientY
  const matrix = svg.getScreenCTM()
  if (!matrix) return
  const local = point.matrixTransform(matrix.inverse())
  let dx = local.x - cx
  let dy = local.y - cy
  const magnitude = Math.hypot(dx, dy)
  if (magnitude > STICK_RADIUS) {
    dx = (dx / magnitude) * STICK_RADIUS
    dy = (dy / magnitude) * STICK_RADIUS
  }
  emit('stick', which, Math.round((dx / STICK_RADIUS) * 32767), Math.round((dy / STICK_RADIUS) * 32767))
}

function grabStick(which: 'left' | 'right', cx: number, cy: number, event: PointerEvent) {
  if (!props.interactive) return
  ;(event.currentTarget as Element | null)?.setPointerCapture?.(event.pointerId)
  moveStick(which, cx, cy, event)
}

function releaseStick(which: 'left' | 'right') {
  if (!props.interactive) return
  emit('stick', which, 0, 0)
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

      <g
        class="trigger"
        :class="{ 'is-on': ltOn, 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="LT"
        @pointerdown="pullTrigger('lt', $event)"
        @pointerup="releaseTrigger('lt')"
        @pointercancel="releaseTrigger('lt')"
        @pointerleave="releaseTrigger('lt')"
        @keydown.enter.prevent="pullTrigger('lt', $event)"
        @keyup.enter.prevent="releaseTrigger('lt')"
        @keydown.space.prevent="pullTrigger('lt', $event)"
        @keyup.space.prevent="releaseTrigger('lt')"
      >
        <rect class="trigger-bg" x="160" y="6" width="108" height="68" rx="20" />
        <rect class="trigger-fill" x="160" y="6" width="108" height="68" rx="20" :style="{ opacity: ltOpacity }" />
        <text class="btn-label" x="214" y="44">LT</text>
      </g>
      <g
        class="trigger"
        :class="{ 'is-on': rtOn, 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="RT"
        @pointerdown="pullTrigger('rt', $event)"
        @pointerup="releaseTrigger('rt')"
        @pointercancel="releaseTrigger('rt')"
        @pointerleave="releaseTrigger('rt')"
        @keydown.enter.prevent="pullTrigger('rt', $event)"
        @keyup.enter.prevent="releaseTrigger('rt')"
        @keydown.space.prevent="pullTrigger('rt', $event)"
        @keyup.space.prevent="releaseTrigger('rt')"
      >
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

      <g
        class="pad-btn shoulder"
        :class="{ 'is-on': active(BIT.LB), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="LB"
        @pointerdown="press(BIT.LB, $event)"
        @pointerup="release(BIT.LB)"
        @pointercancel="release(BIT.LB)"
        @keydown="onKey(BIT.LB, $event)"
        @keyup="onKeyUp(BIT.LB, $event)"
      >
        <rect class="btn-shape" x="154" y="64" width="122" height="40" rx="18" />
        <text class="btn-label" x="215" y="89">LB</text>
      </g>
      <g
        class="pad-btn shoulder"
        :class="{ 'is-on': active(BIT.RB), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="RB"
        @pointerdown="press(BIT.RB, $event)"
        @pointerup="release(BIT.RB)"
        @pointercancel="release(BIT.RB)"
        @keydown="onKey(BIT.RB, $event)"
        @keyup="onKeyUp(BIT.RB, $event)"
      >
        <rect class="btn-shape" x="404" y="64" width="122" height="40" rx="18" />
        <text class="btn-label" x="465" y="89">RB</text>
      </g>

      <g
        class="pad-btn dpad"
        :class="{ 'is-on': active(BIT.UP), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="D-Pad Up"
        @pointerdown="press(BIT.UP, $event)"
        @pointerup="release(BIT.UP)"
        @pointercancel="release(BIT.UP)"
        @keydown="onKey(BIT.UP, $event)"
        @keyup="onKeyUp(BIT.UP, $event)"
      >
        <rect class="btn-shape" x="209" y="142" width="32" height="46" rx="9" />
        <text class="dpad-glyph" x="225" y="160">▲</text>
      </g>
      <g
        class="pad-btn dpad"
        :class="{ 'is-on': active(BIT.DOWN), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="D-Pad Down"
        @pointerdown="press(BIT.DOWN, $event)"
        @pointerup="release(BIT.DOWN)"
        @pointercancel="release(BIT.DOWN)"
        @keydown="onKey(BIT.DOWN, $event)"
        @keyup="onKeyUp(BIT.DOWN, $event)"
      >
        <rect class="btn-shape" x="209" y="174" width="32" height="46" rx="9" />
        <text class="dpad-glyph" x="225" y="210">▼</text>
      </g>
      <g
        class="pad-btn dpad"
        :class="{ 'is-on': active(BIT.LEFT), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="D-Pad Left"
        @pointerdown="press(BIT.LEFT, $event)"
        @pointerup="release(BIT.LEFT)"
        @pointercancel="release(BIT.LEFT)"
        @keydown="onKey(BIT.LEFT, $event)"
        @keyup="onKeyUp(BIT.LEFT, $event)"
      >
        <rect class="btn-shape" x="177" y="172" width="46" height="32" rx="9" />
        <text class="dpad-glyph" x="196" y="193">◀</text>
      </g>
      <g
        class="pad-btn dpad"
        :class="{ 'is-on': active(BIT.RIGHT), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="D-Pad Right"
        @pointerdown="press(BIT.RIGHT, $event)"
        @pointerup="release(BIT.RIGHT)"
        @pointercancel="release(BIT.RIGHT)"
        @keydown="onKey(BIT.RIGHT, $event)"
        @keyup="onKeyUp(BIT.RIGHT, $event)"
      >
        <rect class="btn-shape" x="224" y="172" width="46" height="32" rx="9" />
        <text class="dpad-glyph" x="243" y="193">▶</text>
      </g>

      <g
        class="pad-btn face"
        :class="{ 'is-on': active(BIT.Y), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        :aria-label="faceGlyph(BIT.Y)"
        @pointerdown="press(BIT.Y, $event)"
        @pointerup="release(BIT.Y)"
        @pointercancel="release(BIT.Y)"
        @keydown="onKey(BIT.Y, $event)"
        @keyup="onKeyUp(BIT.Y, $event)"
      >
        <circle class="btn-shape" cx="455" cy="148" r="21" />
        <text class="btn-label" x="455" y="154">{{ faceGlyph(BIT.Y) }}</text>
      </g>
      <g
        class="pad-btn face"
        :class="{ 'is-on': active(BIT.B), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        :aria-label="faceGlyph(BIT.B)"
        @pointerdown="press(BIT.B, $event)"
        @pointerup="release(BIT.B)"
        @pointercancel="release(BIT.B)"
        @keydown="onKey(BIT.B, $event)"
        @keyup="onKeyUp(BIT.B, $event)"
      >
        <circle class="btn-shape" cx="491" cy="184" r="21" />
        <text class="btn-label" x="491" y="190">{{ faceGlyph(BIT.B) }}</text>
      </g>
      <g
        class="pad-btn face"
        :class="{ 'is-on': active(BIT.A), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        :aria-label="faceGlyph(BIT.A)"
        @pointerdown="press(BIT.A, $event)"
        @pointerup="release(BIT.A)"
        @pointercancel="release(BIT.A)"
        @keydown="onKey(BIT.A, $event)"
        @keyup="onKeyUp(BIT.A, $event)"
      >
        <circle class="btn-shape" cx="455" cy="220" r="21" />
        <text class="btn-label" x="455" y="226">{{ faceGlyph(BIT.A) }}</text>
      </g>
      <g
        class="pad-btn face"
        :class="{ 'is-on': active(BIT.X), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        :aria-label="faceGlyph(BIT.X)"
        @pointerdown="press(BIT.X, $event)"
        @pointerup="release(BIT.X)"
        @pointercancel="release(BIT.X)"
        @keydown="onKey(BIT.X, $event)"
        @keyup="onKeyUp(BIT.X, $event)"
      >
        <circle class="btn-shape" cx="419" cy="184" r="21" />
        <text class="btn-label" x="419" y="190">{{ faceGlyph(BIT.X) }}</text>
      </g>

      <g
        class="stick"
        :class="{ 'is-interactive': interactive }"
        transform="translate(272 268)"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'slider' : undefined"
        aria-label="左摇杆"
        @pointerdown="grabStick('left', 272, 268, $event)"
        @pointermove="moveStick('left', 272, 268, $event)"
        @pointerup="releaseStick('left')"
        @pointercancel="releaseStick('left')"
      >
        <circle class="stick-hit" r="40" />
        <circle class="stick-base" r="40" />
        <g class="stick-knob" :transform="knobTransform(pad.lx, pad.ly)">
          <circle class="stick-knob-body" r="24" />
          <circle class="stick-knob-dimple" r="8" />
        </g>
      </g>
      <g
        class="stick"
        :class="{ 'is-interactive': interactive }"
        transform="translate(408 268)"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'slider' : undefined"
        aria-label="右摇杆"
        @pointerdown="grabStick('right', 408, 268, $event)"
        @pointermove="moveStick('right', 408, 268, $event)"
        @pointerup="releaseStick('right')"
        @pointercancel="releaseStick('right')"
      >
        <circle class="stick-hit" r="40" />
        <circle class="stick-base" r="40" />
        <g class="stick-knob" :transform="knobTransform(pad.rx, pad.ry)">
          <circle class="stick-knob-body" r="24" />
          <circle class="stick-knob-dimple" r="8" />
        </g>
      </g>

      <g
        class="pad-btn pill-btn"
        :class="{ 'is-on': active(BIT.BACK), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="返回"
        @pointerdown="press(BIT.BACK, $event)"
        @pointerup="release(BIT.BACK)"
        @pointercancel="release(BIT.BACK)"
        @keydown="onKey(BIT.BACK, $event)"
        @keyup="onKeyUp(BIT.BACK, $event)"
      >
        <rect class="btn-shape" x="293" y="190" width="40" height="28" rx="9" />
        <title>返回</title>
      </g>
      <g
        class="pad-btn pill-btn"
        :class="{ 'is-on': active(BIT.START), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="开始"
        @pointerdown="press(BIT.START, $event)"
        @pointerup="release(BIT.START)"
        @pointercancel="release(BIT.START)"
        @keydown="onKey(BIT.START, $event)"
        @keyup="onKeyUp(BIT.START, $event)"
      >
        <rect class="btn-shape" x="347" y="190" width="40" height="28" rx="9" />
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

.controller-svg * {
  pointer-events: none;
}

/*
 * Only the test page's interactive pads react; the live view stays inert.
 * The descendant selector matters: `pointer-events` is inherited in SVG, and
 * the reset above would otherwise leave the shapes themselves untouchable.
 */
.controller-svg .is-interactive,
.controller-svg .is-interactive * {
  pointer-events: auto;
  cursor: pointer;
  touch-action: none;
}

.is-interactive:focus-visible {
  outline: none;
}

.is-interactive:focus-visible .btn-shape,
.is-interactive:focus-visible .trigger-bg,
.is-interactive:focus-visible .stick-base {
  stroke: var(--ui-primary);
  stroke-width: 2.2;
}

.stick-hit {
  fill: transparent;
}

.controller-svg .stick.is-interactive,
.controller-svg .stick.is-interactive * {
  cursor: grab;
}

.controller-svg .stick.is-interactive:active,
.controller-svg .stick.is-interactive:active * {
  cursor: grabbing;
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
