import { computed, watch } from 'vue'
import { BIT } from '@/lib/labels'
import * as bridge from '@/lib/tauri'
import type { SimKind, Snapshot } from '@/types/protocol'
import { useApp } from './useApp'

/**
 * Keyboard shortcuts that drive the virtual controller.
 *
 * These live at app level, not on the test page, because the virtual pad is a
 * device and not a view: a real controller keeps sending input while you are
 * on the mapping page or inside the capture wizard, and this one has to do the
 * same. They are only live while the pad is connected and never fire while the
 * user is typing, so they cannot fight a text field.
 *
 * `C` connects / disconnects, so the whole test bench is reachable from the
 * keyboard alone (useful when the window has no pointer focus, and kind to
 * anyone who would rather not aim at small SVG buttons).
 */

type Shortcut =
  | { kind: 'button'; bit: number }
  | { kind: 'trigger'; which: 'lt' | 'rt' }

const SHORTCUTS: Record<string, Shortcut> = {
  KeyJ: { kind: 'button', bit: BIT.A },
  KeyK: { kind: 'button', bit: BIT.B },
  KeyL: { kind: 'button', bit: BIT.X },
  Semicolon: { kind: 'button', bit: BIT.Y },
  KeyQ: { kind: 'button', bit: BIT.LB },
  KeyE: { kind: 'button', bit: BIT.RB },
  ArrowUp: { kind: 'button', bit: BIT.UP },
  ArrowDown: { kind: 'button', bit: BIT.DOWN },
  ArrowLeft: { kind: 'button', bit: BIT.LEFT },
  ArrowRight: { kind: 'button', bit: BIT.RIGHT },
  Enter: { kind: 'button', bit: BIT.START },
  Backspace: { kind: 'button', bit: BIT.BACK },
  KeyW: { kind: 'trigger', which: 'lt' },
  KeyS: { kind: 'trigger', which: 'rt' },
}

/**
 * `KeyboardEvent.code` is the physical key and is what the table above uses.
 * Synthetic input from a test harness sometimes only fills `key`, so fall back
 * to the engraved character.
 */
const CODE_BY_KEY: Record<string, string> = {
  j: 'KeyJ',
  k: 'KeyK',
  l: 'KeyL',
  ';': 'Semicolon',
  q: 'KeyQ',
  e: 'KeyE',
  w: 'KeyW',
  s: 'KeyS',
  ArrowUp: 'ArrowUp',
  ArrowDown: 'ArrowDown',
  ArrowLeft: 'ArrowLeft',
  ArrowRight: 'ArrowRight',
  Enter: 'Enter',
  Backspace: 'Backspace',
}

/** Keys the virtual pad is holding, so auto-repeat does not spam the backend. */
const held = new Set<string>()
let installed = false
let active = false
let applySnapshot: ((snapshot: Snapshot) => void) | null = null
let currentKind: () => SimKind = () => 'xbox'
/** Connecting is only offered on the test page; disconnecting works anywhere. */
let onTestPage = () => false

function isTypingTarget(target: EventTarget | null): boolean {
  const element = target as HTMLElement | null
  if (!element) return false
  const tag = element.tagName?.toLowerCase()
  return tag === 'input' || tag === 'textarea' || tag === 'select' || element.isContentEditable
}

/**
 * True when the focused control has its own meaning for Enter/Space. Without
 * this, pressing Enter to activate "Connect" would also press the virtual
 * Start button.
 */
function isActivatableTarget(target: EventTarget | null): boolean {
  const element = target as HTMLElement | null
  if (!element) return false
  const tag = element.tagName?.toLowerCase()
  return tag === 'button' || tag === 'a' || tag === 'summary' || element.getAttribute?.('role') === 'button'
}

function resolve(event: KeyboardEvent): { id: string; shortcut: Shortcut } | null {
  const direct = SHORTCUTS[event.code]
  if (direct) return { id: event.code, shortcut: direct }
  const key = event.key ?? ''
  const code = CODE_BY_KEY[key] ?? CODE_BY_KEY[key.toLowerCase()]
  if (code && SHORTCUTS[code]) return { id: code, shortcut: SHORTCUTS[code] }
  return null
}

function run(shortcut: Shortcut, down: boolean) {
  if (shortcut.kind === 'button') {
    void bridge.simButton(shortcut.bit, down).catch(() => undefined)
  } else {
    void bridge.simTrigger(shortcut.which, down ? 255 : 0).catch(() => undefined)
  }
}

/** Connect if disconnected, disconnect if connected. */
function toggleConnection() {
  void toggle()
    .then((snapshot) => applySnapshot?.(snapshot))
    .catch(() => undefined)
}

let toggle: () => Promise<Snapshot> = () => bridge.simDisconnect()

function onKeyDown(event: KeyboardEvent) {
  if (isTypingTarget(event.target)) return
  if (event.metaKey || event.ctrlKey || event.altKey) return

  // `C` toggles the pad. Disconnecting works from any page (it is the same
  // thing as unplugging a controller); connecting is limited to the test page
  // so a stray keypress elsewhere cannot hide real hardware.
  if (event.code === 'KeyC' || event.key?.toLowerCase() === 'c') {
    if (event.repeat) return
    if (!active && !onTestPage()) return
    event.preventDefault()
    toggleConnection()
    return
  }

  if (!active) return
  const hit = resolve(event)
  if (!hit) return
  const alreadyHeld = held.has(hit.id)
  // Enter / Space belong to the focused control when it has one. This only
  // suppresses the *press*: a release must always be delivered, otherwise a
  // key pressed while focus was elsewhere would stay "held" on the virtual pad
  // after focus moved to a button, and the 2 s toggle gesture would fire.
  if (!alreadyHeld && (event.key === 'Enter' || event.key === ' ') && isActivatableTarget(event.target)) {
    return
  }
  // Arrow keys and Backspace would scroll or navigate otherwise.
  event.preventDefault()
  if (alreadyHeld) return
  held.add(hit.id)
  run(hit.shortcut, true)
}

function onKeyUp(event: KeyboardEvent) {
  // Always release what this layer pressed, whatever has focus now: a key
  // pressed while focus was elsewhere must not stay "held" on the virtual pad,
  // or the 2 s toggle gesture would fire on its own.
  const hit = resolve(event)
  const id = hit?.id ?? CODE_BY_KEY[event.key ?? '']
  const shortcut = hit?.shortcut ?? (id ? SHORTCUTS[id] : undefined)
  if (!id || !shortcut) return
  // Only report a release for a key this layer actually pressed, so an Enter
  // that activated a focused button does not also release the Start button.
  if (!held.delete(id)) return
  event.preventDefault()
  run(shortcut, false)
}

function onBlur() {
  if (!held.size) return
  held.clear()
  void bridge.simReleaseAll().catch(() => undefined)
}

function install() {
  if (installed || typeof window === 'undefined') return
  installed = true
  window.addEventListener('keydown', onKeyDown)
  window.addEventListener('keyup', onKeyUp)
  window.addEventListener('blur', onBlur)
}

/**
 * Keeps the shortcut layer in sync with the virtual pad. Call once, from the
 * root component.
 *
 * `onTestPage` gates the *connect* half of `C`; pass a reactive getter so a
 * route change takes effect immediately.
 */
export function useSimShortcuts(routeName: () => string | undefined) {
  const { state, command } = useApp()
  install()
  onTestPage = () => routeName() === 'test'

  applySnapshot = (snapshot) => {
    state.snapshot = snapshot
  }
  currentKind = () => state.snapshot?.sim.kind ?? 'xbox'
  toggle = async () => {
    const off = await command(() => bridge.simDisconnect())
    if (!off.sim.active) {
      return command(() => bridge.simConnect(currentKind()))
    }
    return off
  }

  const connected = computed(() => Boolean(state.snapshot?.sim.active))

  watch(
    connected,
    (on) => {
      active = on
      if (!on && held.size) held.clear()
    },
    { immediate: true }
  )
}
