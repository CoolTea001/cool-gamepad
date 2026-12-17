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
const ltOpacity = computed(() => (0.06 + (lt.value / 255) * 0.78).toFixed(3))
const rtOpacity = computed(() => (0.06 + (rt.value / 255) * 0.78).toFixed(3))
const ltOn = computed(() => props.connected && lt.value > 24)
const rtOn = computed(() => props.connected && rt.value > 24)

/** Knurling on the two stick caps: 40 evenly spaced tick marks. */
const TICKS = Array.from({ length: 40 }, (_, index) => index * 9)

function active(bit: number): boolean {
  return props.connected && (props.pad.buttons & bit) !== 0
}

function faceGlyph(bit: number): string {
  return faceLabel(props.style, bit)
}

function knobTransform(x: number, y: number): string {
  const tx = ((Number(x) / 32767) * 14).toFixed(1)
  const ty = ((Number(y) / 32767) * 14).toFixed(1)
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
      class="controller-svg block size-full select-none"
      :class="connected ? '' : 'opacity-40 saturate-50'"
      viewBox="0 0 601 407"
      preserveAspectRatio="xMidYMid meet"
      role="img"
      aria-label="实时手柄状态"
    >
      <!-- Triggers sit behind the top shell. -->
      <g
        class="pad-btn trigger"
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
        <rect class="trigger-bg" x="136" y="16" width="62" height="42" rx="12" />
        <rect class="trigger-fill" x="136" y="16" width="62" height="42" rx="12" :style="{ opacity: ltOpacity }" />
        <text class="trigger-label" x="167" y="35">LT</text>
      </g>
      <g
        class="pad-btn trigger"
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
        <rect class="trigger-bg" x="403" y="16" width="62" height="42" rx="12" />
        <rect class="trigger-fill" x="403" y="16" width="62" height="42" rx="12" :style="{ opacity: rtOpacity }" />
        <text class="trigger-label" x="434" y="35">RT</text>
      </g>

      <!-- Controller silhouette. -->
      <path
        class="pad-body"
        d="M 305 59 C 297.2 59 289.8 59 282 59 C 274.2 59 265.7 59.3 258 59 C 250.3 58.7 242.3 58.7 236 57 C 229.7 55.3 226.2 50.8 220 49 C 213.8 47.2 204.5 46.2 199 46 C 193.5 45.8 192 46.7 187 48 C 182 49.3 175 52 169 54 C 163 56 156.5 57.5 151 60 C 145.5 62.5 140 65 136 69 C 132 73 130.7 79.7 127 84 C 123.3 88.3 117.5 90.5 114 95 C 110.5 99.5 108.5 105.5 106 111 C 103.5 116.5 101.3 122.3 99 128 C 96.7 133.7 94.2 139.2 92 145 C 89.8 150.8 88.2 157.2 86 163 C 83.8 168.8 81.2 174.2 79 180 C 76.8 185.8 74.8 191.8 73 198 C 71.2 204.2 69.7 210.7 68 217 C 66.3 223.3 64.7 229.7 63 236 C 61.3 242.3 59.5 248.5 58 255 C 56.5 261.5 55.2 268.2 54 275 C 52.8 281.8 51.7 288.7 51 296 C 50.3 303.3 49.8 311.5 50 319 C 50.2 326.5 50.7 334.3 52 341 C 53.3 347.7 55.3 353.7 58 359 C 60.7 364.3 64 369 68 373 C 72 377 76.2 381.2 82 383 C 87.8 384.8 96.8 385.2 103 384 C 109.2 382.8 114.2 379.2 119 376 C 123.8 372.8 127.8 368.8 132 365 C 136.2 361.2 140 357 144 353 C 148 349 152 345 156 341 C 160 337 163.8 332.8 168 329 C 172.2 325.2 176.3 321.3 181 318 C 185.7 314.7 190.5 311.5 196 309 C 201.5 306.5 207.2 304.2 214 303 C 220.8 301.8 229.2 302.2 237 302 C 244.8 301.8 253.5 302 261 302 C 268.5 302 274.7 302 282 302 C 289.3 302 297.2 302 305 302 C 312.8 302 321.5 302 329 302 C 336.5 302 342.5 302 350 302 C 357.5 302 366.2 301.8 374 302 C 381.8 302.2 390.2 301.8 397 303 C 403.8 304.2 409.5 306.5 415 309 C 420.5 311.5 425.3 314.7 430 318 C 434.7 321.3 438.8 325.2 443 329 C 447.2 332.8 451 337 455 341 C 459 345 463 349 467 353 C 471 357 474.8 361.2 479 365 C 483.2 368.8 487.2 372.8 492 376 C 496.8 379.2 501.8 382.8 508 384 C 514.2 385.2 523.2 384.8 529 383 C 534.8 381.2 539 377 543 373 C 547 369 550.3 364.3 553 359 C 555.7 353.7 557.7 347.7 559 341 C 560.3 334.3 560.8 326.5 561 319 C 561.2 311.5 560.7 303.3 560 296 C 559.3 288.7 558.2 281.8 557 275 C 555.8 268.2 554.5 261.5 553 255 C 551.5 248.5 549.7 242.3 548 236 C 546.3 229.7 544.7 223.3 543 217 C 541.3 210.7 539.8 204.2 538 198 C 536.2 191.8 534.2 185.8 532 180 C 529.8 174.2 527.2 168.8 525 163 C 522.8 157.2 521.2 150.8 519 145 C 516.8 139.2 514.3 133.7 512 128 C 509.7 122.3 507.5 116.5 505 111 C 502.5 105.5 500.5 99.5 497 95 C 493.5 90.5 487.7 88.3 484 84 C 480.3 79.7 479 73 475 69 C 471 65 465.5 62.5 460 60 C 454.5 57.5 448 56 442 54 C 436 52 429 49.3 424 48 C 419 46.7 417.5 45.8 412 46 C 406.5 46.2 397.2 47.2 391 49 C 384.8 50.8 381.3 55.3 375 57 C 368.7 58.7 360.7 58.7 353 59 C 345.3 59.3 337 59 329 59 C 321 59 312.8 59 305 59 Z"
      />

      <!-- LB / RB bumper shoulders. -->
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
        <path
          class="shoulder-shape"
          d="M 131 78 C 140 63 160 53 185 48 C 203 45 222 48 238 61 L 226 77 C 214 70 198 67 180 69 C 164 71 148 75 137 81 Z"
        />
        <text class="shoulder-label" x="187" y="62">LB</text>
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
        <path
          class="shoulder-shape"
          d="M 480 78 C 471 63 451 53 426 48 C 408 45 389 48 373 61 L 385 77 C 397 70 413 67 431 69 C 447 71 463 75 474 81 Z"
        />
        <text class="shoulder-label" x="424" y="62">RB</text>
      </g>

      <!-- Raised centre shell with the guide button. -->
      <path
        class="pad-shell"
        d="M 237 59 H 374 C 379 65 382 77 383 84 C 383 89 376 93 368 99 L 354 111 C 350 116 345 119 337 119 H 274 C 266 119 261 116 257 111 L 243 99 C 235 93 228 89 228 84 C 229 77 232 65 237 59 Z"
      />
      <g class="guide" aria-hidden="true">
        <circle class="guide-halo" cx="305.5" cy="90" r="21" />
        <path class="guide-x" d="M 296.5 77.5 Q 305.8 88.5 314.5 102.5 M 314.5 77.5 Q 305.2 88.5 296.5 102.5" />
      </g>

      <!-- Left stick. Pressing it is L3. -->
      <g
        class="stick"
        :class="{ 'is-on': active(BIT.L3), 'is-interactive': interactive }"
        transform="translate(172 150)"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'slider' : undefined"
        aria-label="左摇杆，按下为 L3"
        @pointerdown="grabStick('left', 172, 150, $event)"
        @pointermove="moveStick('left', 172, 150, $event)"
        @pointerup="releaseStick('left')"
        @pointercancel="releaseStick('left')"
      >
        <circle class="stick-hit" r="40" />
        <circle class="stick-well" r="40" />
        <g class="stick-knob" :transform="knobTransform(pad.lx, pad.ly)">
          <circle class="stick-cap" r="29" />
          <g class="stick-ticks">
            <line v-for="angle in TICKS" :key="angle" x1="0" y1="-22.5" x2="0" y2="-27.5" :transform="`rotate(${angle})`" />
          </g>
          <text class="stick-btn-label" x="0" y="0.5">L3</text>
        </g>
      </g>

      <!-- D-pad: shared plate and cross, with one hit target per arm. -->
      <g class="dpad" transform="translate(238 231)">
        <circle class="dpad-plate" r="45" />
        <path
          class="dpad-plus"
          d="M -9 -36 H 9 Q 12 -36 12 -33 V -12 H 33 Q 36 -12 36 -9 V 9 Q 36 12 33 12 H 12 V 33 Q 12 36 9 36 H -9 Q -12 36 -12 33 V 12 H -33 Q -36 12 -36 9 V -9 Q -36 -12 -33 -12 H -12 V -33 Q -12 -36 -9 -36 Z"
        />
        <g
          class="pad-btn dpad-btn"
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
          <rect class="dpad-arm" x="-12" y="-35" width="24" height="35" rx="3" />
        </g>
        <g
          class="pad-btn dpad-btn"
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
          <rect class="dpad-arm" x="-12" y="0" width="24" height="35" rx="3" />
        </g>
        <g
          class="pad-btn dpad-btn"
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
          <rect class="dpad-arm" x="-35" y="-12" width="35" height="24" rx="3" />
        </g>
        <g
          class="pad-btn dpad-btn"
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
          <rect class="dpad-arm" x="0" y="-12" width="35" height="24" rx="3" />
        </g>
      </g>

      <!-- View / Menu buttons. -->
      <g
        class="pad-btn mini"
        :class="{ 'is-on': active(BIT.BACK), 'is-interactive': interactive }"
        transform="translate(269 148)"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="返回"
        @pointerdown="press(BIT.BACK, $event)"
        @pointerup="release(BIT.BACK)"
        @pointercancel="release(BIT.BACK)"
        @keydown="onKey(BIT.BACK, $event)"
        @keyup="onKeyUp(BIT.BACK, $event)"
      >
        <circle class="mini-disc" r="12" />
        <g class="mini-icon">
          <rect x="-6.5" y="-4.8" width="7.4" height="6.4" rx="1.4" />
          <rect x="-0.9" y="-1.6" width="7.4" height="6.4" rx="1.4" />
        </g>
      </g>
      <g
        class="pad-btn mini"
        :class="{ 'is-on': active(BIT.START), 'is-interactive': interactive }"
        transform="translate(342 148)"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="开始"
        @pointerdown="press(BIT.START, $event)"
        @pointerup="release(BIT.START)"
        @pointercancel="release(BIT.START)"
        @keydown="onKey(BIT.START, $event)"
        @keyup="onKeyUp(BIT.START, $event)"
      >
        <circle class="mini-disc" r="12" />
        <g class="mini-icon">
          <path d="M -4.5 -3.5 H 4.5 M -4.5 0 H 4.5 M -4.5 3.5 H 4.5" />
        </g>
      </g>

      <!-- Face buttons, coloured like the letters printed on an Xbox pad. -->
      <g
        class="pad-btn face face-y"
        :class="{ 'is-on': active(BIT.Y), 'is-interactive': interactive }"
        transform="translate(438 114)"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        :aria-label="faceGlyph(BIT.Y)"
        @pointerdown="press(BIT.Y, $event)"
        @pointerup="release(BIT.Y)"
        @pointercancel="release(BIT.Y)"
        @keydown="onKey(BIT.Y, $event)"
        @keyup="onKeyUp(BIT.Y, $event)"
      >
        <circle class="face-disc" r="17" />
        <text class="face-letter" x="0" y="0.5">{{ faceGlyph(BIT.Y) }}</text>
      </g>
      <g
        class="pad-btn face face-b"
        :class="{ 'is-on': active(BIT.B), 'is-interactive': interactive }"
        transform="translate(474 150)"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        :aria-label="faceGlyph(BIT.B)"
        @pointerdown="press(BIT.B, $event)"
        @pointerup="release(BIT.B)"
        @pointercancel="release(BIT.B)"
        @keydown="onKey(BIT.B, $event)"
        @keyup="onKeyUp(BIT.B, $event)"
      >
        <circle class="face-disc" r="17" />
        <text class="face-letter" x="0" y="0.5">{{ faceGlyph(BIT.B) }}</text>
      </g>
      <g
        class="pad-btn face face-a"
        :class="{ 'is-on': active(BIT.A), 'is-interactive': interactive }"
        transform="translate(438 186)"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        :aria-label="faceGlyph(BIT.A)"
        @pointerdown="press(BIT.A, $event)"
        @pointerup="release(BIT.A)"
        @pointercancel="release(BIT.A)"
        @keydown="onKey(BIT.A, $event)"
        @keyup="onKeyUp(BIT.A, $event)"
      >
        <circle class="face-disc" r="17" />
        <text class="face-letter" x="0" y="0.5">{{ faceGlyph(BIT.A) }}</text>
      </g>
      <g
        class="pad-btn face face-x"
        :class="{ 'is-on': active(BIT.X), 'is-interactive': interactive }"
        transform="translate(402 150)"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        :aria-label="faceGlyph(BIT.X)"
        @pointerdown="press(BIT.X, $event)"
        @pointerup="release(BIT.X)"
        @pointercancel="release(BIT.X)"
        @keydown="onKey(BIT.X, $event)"
        @keyup="onKeyUp(BIT.X, $event)"
      >
        <circle class="face-disc" r="17" />
        <text class="face-letter" x="0" y="0.5">{{ faceGlyph(BIT.X) }}</text>
      </g>

      <!-- Right stick. Pressing it is R3. -->
      <g
        class="stick"
        :class="{ 'is-on': active(BIT.R3), 'is-interactive': interactive }"
        transform="translate(373 231)"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'slider' : undefined"
        aria-label="右摇杆，按下为 R3"
        @pointerdown="grabStick('right', 373, 231, $event)"
        @pointermove="moveStick('right', 373, 231, $event)"
        @pointerup="releaseStick('right')"
        @pointercancel="releaseStick('right')"
      >
        <circle class="stick-hit" r="40" />
        <circle class="stick-well" r="40" />
        <g class="stick-knob" :transform="knobTransform(pad.rx, pad.ry)">
          <circle class="stick-cap" r="29" />
          <g class="stick-ticks">
            <line v-for="angle in TICKS" :key="angle" x1="0" y1="-22.5" x2="0" y2="-27.5" :transform="`rotate(${angle})`" />
          </g>
          <text class="stick-btn-label" x="0" y="0.5">R3</text>
        </g>
      </g>
    </svg>

    <div v-if="!connected" class="pointer-events-none absolute inset-0 grid place-items-center text-sm text-muted">
      未连接手柄
    </div>
  </div>
</template>

<style scoped>
.controller-svg {
  --pad-body: #404040;
  --pad-shell: #6f6f6f;
  --pad-well: #4d4d4d;
  --pad-plus: #797979;
  --pad-cap: #a5a5a5;
  --pad-button: #6f6f6f;
  --pad-y: #f6b702;
  --pad-x: #0074bd;
  --pad-b: #e2231a;
  --pad-a: #02b757;
  user-select: none;
  pointer-events: none;
  filter: drop-shadow(0 18px 28px rgb(0 0 0 / 0.28));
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

.is-interactive:focus-visible .face-disc,
.is-interactive:focus-visible .mini-disc,
.is-interactive:focus-visible .shoulder-shape,
.is-interactive:focus-visible .trigger-bg,
.is-interactive:focus-visible .dpad-arm,
.is-interactive:focus-visible .stick-well {
  stroke: var(--ui-primary);
  stroke-width: 2;
}

/* ---- shell ------------------------------------------------------------- */

.pad-body {
  fill: var(--pad-body);
}

.pad-shell {
  fill: var(--pad-shell);
}

.shoulder-shape {
  fill: var(--pad-shell);
  transition: fill 0.08s ease;
}

.shoulder-label {
  fill: #f2f2f2;
  font-family: var(--font-sans);
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.04em;
  text-anchor: middle;
  dominant-baseline: central;
}

.shoulder.is-on .shoulder-shape {
  fill: var(--ui-primary);
}

.shoulder.is-on .shoulder-label {
  fill: #2a1c14;
}

.guide-halo {
  fill: #f8f8f8;
}

.guide-x {
  fill: none;
  stroke: var(--pad-body);
  stroke-width: 4.6;
  stroke-linecap: round;
}

/* ---- triggers ---------------------------------------------------------- */

.trigger-bg {
  fill: #575757;
  stroke: #6f6f6f;
  stroke-width: 1;
}

.trigger-fill {
  fill: var(--ui-primary);
  transition: opacity 0.05s linear;
}

.trigger-label {
  fill: #ededed;
  font-family: var(--font-sans);
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.04em;
  text-anchor: middle;
  dominant-baseline: central;
}

.trigger.is-on .trigger-label {
  fill: #2a1c14;
}

/* ---- analog sticks ----------------------------------------------------- */

.stick.is-interactive,
.stick.is-interactive * {
  cursor: grab;
}

.stick.is-interactive:active,
.stick.is-interactive:active * {
  cursor: grabbing;
}

.stick-hit {
  fill: transparent;
}

.stick-well {
  fill: var(--pad-well);
  transition: stroke 0.08s ease;
}

.stick-cap {
  fill: var(--pad-cap);
  transition: fill 0.08s ease;
}

.stick-ticks line {
  stroke: #f4f4f4;
  stroke-width: 1.7;
  stroke-linecap: round;
}

.stick-btn-label {
  fill: #3f3f3f;
  font-family: var(--font-sans);
  font-size: 9px;
  font-weight: 800;
  letter-spacing: 0.02em;
  text-anchor: middle;
  dominant-baseline: central;
}

/* L3 / R3: pressing the stick lights it up like a face button. */
.stick.is-on .stick-well {
  stroke: var(--ui-primary);
  stroke-width: 2;
  filter: drop-shadow(0 0 6px color-mix(in oklab, var(--ui-primary) 55%, transparent));
}

.stick.is-on .stick-cap {
  fill: var(--ui-primary);
}

.stick.is-on .stick-ticks line {
  stroke: #2a1c14;
}

.stick.is-on .stick-btn-label {
  fill: #2a1c14;
}

/* ---- d-pad ------------------------------------------------------------- */

.dpad-plate {
  fill: var(--pad-well);
}

.dpad-plus {
  fill: var(--pad-plus);
  stroke: #f4f4f4;
  stroke-width: 1.8;
  stroke-linejoin: round;
}

.dpad-arm {
  fill: transparent;
  transition: fill 0.06s ease;
}

.dpad-btn.is-on .dpad-arm {
  fill: var(--ui-primary);
}

/* ---- view / menu buttons ----------------------------------------------- */

.mini-disc {
  fill: var(--pad-button);
  transition: fill 0.08s ease;
}

.mini-icon * {
  fill: none;
  stroke: #f2f2f2;
  stroke-width: 1.4;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.mini.is-on .mini-disc {
  fill: var(--ui-primary);
}

.mini.is-on .mini-icon * {
  stroke: #2a1c14;
}

/* ---- face buttons ------------------------------------------------------ */

.face-disc {
  fill: var(--pad-button);
  transition: fill 0.08s ease;
}

.face-letter {
  font-family: var(--font-sans);
  font-size: 23px;
  font-weight: 800;
  letter-spacing: -0.02em;
  text-anchor: middle;
  dominant-baseline: central;
}

.face-y .face-letter {
  fill: var(--pad-y);
}

.face-x .face-letter {
  fill: var(--pad-x);
}

.face-b .face-letter {
  fill: var(--pad-b);
}

.face-a .face-letter {
  fill: var(--pad-a);
}

.face.is-on .face-disc {
  fill: var(--ui-primary);
  filter: drop-shadow(0 0 7px color-mix(in oklab, var(--ui-primary) 58%, transparent));
}

.face.is-on .face-letter {
  fill: #2a1c14;
}
</style>
